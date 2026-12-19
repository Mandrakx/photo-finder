use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    tauri_build::build();

    if cfg!(windows) && env::var("TARGET").unwrap() == "x86_64-pc-windows-msvc" {
        prepare_face_runtime();
        prepare_metadata_runtime();
    }
}

fn prepare_face_runtime() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let repo = manifest.parent().unwrap();
    println!("cargo:rerun-if-env-changed=PHOTO_FINDER_FACE_ASSETS");
    let configured = env::var_os("PHOTO_FINDER_FACE_ASSETS");
    let assets = configured
        .as_ref()
        .map(|path| repo.join(path))
        .unwrap_or_else(|| repo.join("target/face-assets"));
    println!("cargo:rerun-if-changed={}", assets.display());
    if configured.is_none() && !assets.exists() {
        assert_ne!(
            env::var("PROFILE").unwrap(),
            "release",
            "Livraison Windows : placer les archives du moteur facial dans target/face-assets ou définir PHOTO_FINDER_FACE_ASSETS."
        );
        println!("cargo:warning=Pour préparer le moteur facial, placer les archives dans target/face-assets ou définir PHOTO_FINDER_FACE_ASSETS.");
        return;
    }

    // OUT_DIR = <profile>/build/<package-hash>/out, including custom target dirs.
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let profile = out.ancestors().nth(3).expect("Cargo profile directory");
    let runtime = profile.join("worker-runtime");
    for path in [
        "worker/distribution",
        "worker/core",
        "worker/faces/stdio_detector.py",
        "worker/faces/stdio_encoder.py",
        "contracts/v1/error-codes.json",
        "src-tauri/tests/qualify-image-runtime.ps1",
    ] {
        println!("cargo:rerun-if-changed={}", repo.join(path).display());
    }
    println!("cargo:rerun-if-changed={}", runtime.display());
    let mut command = Command::new("pwsh");
    command.args(["-NoProfile", "-NonInteractive", "-File"]);
    if runtime.exists() {
        // Une copie du runtime peut avoir perdu les droits hérités nécessaires
        // au chargement de python312.dll par le processus Windows isolé.
        assert!(
            Command::new("pwsh")
                .args(["-NoProfile", "-NonInteractive", "-File"])
                .arg(repo.join("worker/distribution/grant-worker-read.ps1"))
                .arg("-Runtime")
                .arg(&runtime)
                .status()
                .expect("PowerShell 7.4 requis")
                .success(),
            "Impossible de rétablir les droits de lecture du moteur facial"
        );
        // Une sortie Cargo réutilisée doit embarquer les modules faciaux du checkout courant.
        for module in [
            "worker/faces/stdio_detector.py",
            "worker/faces/stdio_encoder.py",
        ] {
            let destination = runtime.join(module);
            println!("cargo:rerun-if-changed={}", destination.display());
            let source = fs::read(repo.join(module)).expect("Lecture du module facial du dépôt");
            if fs::read(&destination).ok().as_deref() != Some(source.as_slice()) {
                let staged = destination.with_extension("py.tmp");
                fs::write(&staged, &source).expect("Préparation du module facial");
                fs::rename(staged, destination).expect("Mise à jour du module facial embarqué");
            }
        }
        command
            .arg(repo.join("src-tauri/tests/qualify-image-runtime.ps1"))
            .arg("-RuntimeRoot")
            .arg(runtime)
            .arg("-FacesOnly");
    } else {
        command
            .arg(repo.join("worker/distribution/prepare-runtime.ps1"))
            .arg("-Archive")
            .arg(assets.join("python.zip"))
            .arg("-FaceAssets")
            .arg(assets)
            .arg("-CargoProfileDirectory")
            .arg(profile);
    }
    assert!(
        command.status().expect("PowerShell 7.4 requis").success(),
        "Préparation du runtime facial en échec"
    );
}

fn prepare_metadata_runtime() {
    println!("cargo:rerun-if-env-changed=PHOTO_FINDER_METADATA_RUNTIME");
    let Some(source) = env::var_os("PHOTO_FINDER_METADATA_RUNTIME") else {
        return;
    };
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let repo = manifest.parent().unwrap();
    let source = repo.join(source);
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let profile = out.ancestors().nth(3).expect("Cargo profile directory");
    let runtime = profile.join("worker-runtime");
    let script = repo.join("worker/distribution/copy-exiftool-runtime.ps1");
    let grant = repo.join("worker/distribution/grant-worker-read.ps1");
    for path in [
        &script,
        &grant,
        &source.join("exiftool"),
        &source.join("strawberry/perl"),
    ] {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    for file in ["strawberry/perl/bin/perl.exe", "exiftool/exiftool"] {
        println!("cargo:rerun-if-changed={}", runtime.join(file).display());
    }
    assert!(
        Command::new("pwsh")
            .args(["-NoProfile", "-NonInteractive", "-File"])
            .arg(script)
            .arg("-StrawberryRoot")
            .arg(source.join("strawberry"))
            .arg("-ExifToolRoot")
            .arg(source.join("exiftool"))
            .arg("-Destination")
            .arg(runtime)
            .arg("-GrantWorkerRead")
            .status()
            .expect("PowerShell 7.4 requis")
            .success(),
        "Préparation du runtime Perl et ExifTool en échec"
    );
}
