"""Audit SRC-001-H artifacts read-only. Report notice coverage, including gaps."""

import argparse
import hashlib
import json
import re
from pathlib import Path, PurePosixPath
from zipfile import ZipFile

from windows_onnx_corpus import GRAPHS


HERE = Path(__file__).resolve().parent
TOKENIZERS_NOTICES = {
    "LICENSE": "c71d239df91726fc519c6eb72d318ec65820627232b2f796219e87dcf35d0ab4",
    "aho-corasick-1.1.3-LICENSE-MIT-NOTICE": "0f96a83840e146e43c0ec96a22ec1f392e0680e6c1226e6f3ba87e0740af850f",
    "anstream-0.6.20-LICENSE-MIT-NOTICE": "6efb0476a1cc085077ed49357026d8c173bf33017278ef440f222fb9cbcb66e6",
    "anstyle-1.0.11-LICENSE-MIT-NOTICE": "6efb0476a1cc085077ed49357026d8c173bf33017278ef440f222fb9cbcb66e6",
    "anstyle-parse-0.2.7-LICENSE-MIT-NOTICE": "6efb0476a1cc085077ed49357026d8c173bf33017278ef440f222fb9cbcb66e6",
    "anstyle-parse-0.2.7-vte-LICENSE-MIT-NOTICE": "c1d4bc00896473e0109ccb4c3c7d21addb55a4ff1a644be204dcfce26612af2a",
    "base64-0.13.1-LICENSE-MIT-NOTICE": "0dd882e53de11566d50f8e8e2d5a651bcf3fabee4987d70f306233cf39094ba7",
    "compact_str-0.9.0-LICENSE-NOTICE": "0d52feec79589df30138dad3800323fe5686b764b73347330a2dfef8ac83efe8",
    "compact_str-0.9.0-rust-num-NOTICE": "9bb205842adac33668bebbe18a2fc310288ed9dd84928d344ef30fec1d516c0a",
    "compact_str-0.9.0-rust-unicode-NOTICE": "dfdaa7ee5a9e62ab85c453cdbdb5666590e73c0e190329354c426da129926e4c",
    "console-0.15.11-LICENSE-NOTICE": "2022c11b24fc1e50fa06a5959e40198a3464f560729ad3d00139abb8a328362d",
    "crossbeam-deque-0.8.6-LICENSE-MIT-NOTICE": "5734ed989dfca1f625b40281ee9f4530f91b2411ec01cb748223e7eb87e201ab",
    "crossbeam-epoch-0.9.18-NOTICE": "36a94f6e3475544a286ba8bc6c73f569ad0ed6b719e5efa4a28374e37e97b041",
    "crossbeam-utils-0.8.21-NOTICE": "9a0cf98715052bfddd7b802cfa561a5499f87327542cc94572ec1f41af20e195",
    "dary_heap-0.3.8-LICENSE-MIT-NOTICE": "23f18e03dc49df91622fe2a76176497404e46ced8a715d9d2b67a7446571cca3",
    "dary_heap-0.3.8-rust-binary-heap-NOTICE": "b71bd43a069ca0641a9ecfe585ca7b3c53b5cc1608f8b68321168698e28b5ea1",
    "env_filter-0.1.3-LICENSE-MIT-NOTICE": "6efb0476a1cc085077ed49357026d8c173bf33017278ef440f222fb9cbcb66e6",
    "env_logger-0.11.8-LICENSE-MIT-NOTICE": "6efb0476a1cc085077ed49357026d8c173bf33017278ef440f222fb9cbcb66e6",
    "futures-channel-0.3.31-LICENSE-MIT-NOTICE": "6652c868f35dfe5e8ef636810a4e576b9d663f3a17fb0f5613ad73583e1b88fd",
    "futures-channel-0.3.31-queue.rs-NOTICE": "9e752188d388918985f0d152d553c7d237d858a9dc2e51b97cb1b20e6c15ec7a",
    "indicatif-0.17.11-LICENSE-NOTICE": "2022c11b24fc1e50fa06a5959e40198a3464f560729ad3d00139abb8a328362d",
    "jiff-0.2.15-LICENSE-MIT-NOTICE": "0f96a83840e146e43c0ec96a22ec1f392e0680e6c1226e6f3ba87e0740af850f",
    "either-1.15.0-NOTICE": "72c05bdd94aaeeb8dd58069ccce0067b34b0bd879c63902c91b342d6581d15d8",
    "esaxx-rs-0.1.10-esa.hxx-NOTICE": "7e6dbcf882430fbe59c89128cb73df53adf35ff930cafbb6669aabd9aefe948f",
    "esaxx-rs-0.1.10-sais.hxx-NOTICE": "bfbc3b33a2032abd032c649637f9df62a7900e7379a474938c3b9adee65fe965",
    "itertools-0.14.0-LICENSE-MIT-NOTICE": "7576269ea71f767b99297934c0b2367532690f8c4badc695edf8e04ab6a1e545",
    "memchr-2.7.5-NOTICE": "f5c2a953b0027d97a86bcec9a29d50222c62c99b23988819e0385c00c1af96f7",
    "ndarray-0.16.1-LICENSE-MIT-NOTICE": "1fd6747d2c8e80f9fa766f57c5888864774621deb85cc2838ccaed727db32d45",
    "ndarray-0.16.1-SciPy-NOTICE": "b2886b23f03614f99fc333e651acdee9101ccaeec20ff2d9499defa508c355ee",
    "numpy-0.25.0-LICENSE-NOTICE": "57088c28c5ea50e729a06c3b04de70c41e496a5b753d75a744e2abbf60a2448f",
    "once_cell-1.21.3-NOTICE": "0ab8e224fb6a0b71624090278f29f3f1b53d183b999e11376372d80e81d82129",
    "onig-6.5.1-LICENSE.md": "e9c1238c5beb73c6cc130160418968058b21d486a7a445f0ceff27d51fbfdc44",
    "onig_sys-69.9.1-LICENSE.md": "71f321038b088358004bee991635ac09e4c703bec467d3c30c06992c0595f189",
    "onig_sys-69.9.1-oniguruma-COPYING": "70ba5469ea0bab6e18a32d7009068f996503168d27be57747e08da34337ff26f",
    "rayon-1.11.0-LICENSE-MIT-NOTICE": "0621878e61f0d0fda054bcbe02df75192c28bde1ecc8289cbd86aeba2dd72720",
    "rayon-core-1.13.0-NOTICE": "09ea7b90181ebd7ad8338a885690465116e99aac5baaee00e5faf2881edd6932",
    "regex-1.11.2-NOTICE": "4ba2ed0820475581fdd2a5325a4eb3d32ad277f1663b58aa386aa02cab325c0e",
    "regex-automata-0.4.10-LICENSE-MIT-NOTICE": "6485b8ed310d3f0340bf1ad1f47645069ce4069dcc6bb46c7d5c6faf41de1fdb",
    "regex-syntax-0.8.6-LICENSE-UNICODE-NOTICE": "74db5baf44a41b1000312c673544b3374e4198af5605c7f9080a402cec42cfa3",
    "serde-1.0.225-NOTICE": "4263687206f9d8f52f9497ee21a3c5ef7087d1bec144c10e02064c4130316a9e",
    "serde_core-1.0.225-NOTICE": "3a5731687bd58c993a0fb063b156aeef81d8e8092aaae74f30532eb4ebea6ebd",
    "serde_json-1.0.145-NOTICE": "9a86e1abaccd07f5ecf0a1db6faa7466816c260c9416e7939254c6fa1d0f8ddb",
    "smallvec-1.15.1-LICENSE-MIT-NOTICE": "0b28172679e0009b655da42797c03fd163a3379d5cfa67ba1f1655e974a2a1a9",
    "spm_precompiled-0.1.4-NOTICE": "49977a41455808bea37085b2f10e537d1788c5c0fb9171f3831a4d81d52c87a4",
    "unicode-normalization-alignments-0.1.12-NOTICE": "52da60a6d2b96c38b365296a074b0b695f521ddca6547ce1e36d910df43c4dfe",
    "unicode-segmentation-1.12.0-COPYRIGHT-NOTICE": "23860c2a7b5d96b21569afedf033469bab9fe14a1b24a35068b8641c578ce24d",
    "unicode-segmentation-1.12.0-LICENSE-MIT-NOTICE": "7b63ecd5f1902af1b63729947373683c32745c16a10e8e6292e2e2dcd7e90ae0",
}


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def cargo_notice_inventory(tree, native_paths):
    packages = set()
    for line in tree.read_text(encoding="utf-8").splitlines():
        entry = line.lstrip(" |`-")
        match = re.fullmatch(r"([\w-]+) v([^| ]+)\|.*", entry)
        if not match:
            raise ValueError(f"Unrecognized Cargo tree entry: {line}")
        packages.add(f"{match[1]}-{match[2]}")

    # Both local packages come from the same Apache-2.0 tokenizers repository.
    by_package = {"tokenizers-0.22.1": ["LICENSE"], "tokenizers-python-0.22.1": ["LICENSE"]}
    for notice in TOKENIZERS_NOTICES:
        if notice == "LICENSE":
            continue
        owners = [package for package in packages if notice.startswith(package + "-")]
        if len(owners) != 1:
            raise ValueError(f"Expected one Cargo package for notice: {notice}")
        by_package.setdefault(owners[0], []).append(notice)
    if not by_package.keys() <= packages:
        raise ValueError("Missing local tokenizers package in Cargo tree")
    pending = packages - by_package.keys()
    observed = set(native_paths)
    return {
        "graph_package_count": len(packages),
        "packages_with_notice_files": by_package,
        "pending_with_binary_path": sorted(pending & observed),
        "pending_without_binary_path": sorted(pending - observed),
        "binary_paths_outside_graph": sorted(observed - packages),
    }


def audit(root):
    runtime = root / "worker-runtime"
    reference = json.loads((HERE / "results.json").read_bytes())
    artifacts = {**GRAPHS, "tokenizer.json": reference["model_sha256"]["tokenizer.json"]}
    for name, expected in artifacts.items():
        if sha256(runtime / name) != expected:
            raise ValueError(f"SHA-256 mismatch: {name}")

    report = {}
    native_paths = []
    lock = HERE / "requirements-windows-cpu-qualification.txt"
    for line in lock.read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        requirement, expected = line.split(" --hash=sha256:")
        package, version = requirement.split("==")
        wheels = list((root / "verified-wheels").glob(f"{package}-{version}-*.whl"))
        if len(wheels) != 1 or sha256(wheels[0]) != expected:
            raise ValueError(f"Missing, ambiguous or unverified wheel: {requirement}")

        notices = []
        with ZipFile(wheels[0]) as wheel:
            if requirement == "tokenizers==0.22.1":
                extension = "tokenizers/tokenizers.pyd"
                binary = wheel.read(extension)
                if (runtime / "packages" / extension).read_bytes() != binary:
                    raise ValueError(f"Installed extension differs: {extension}")
                paths = re.findall(rb"[\\/]([a-z][a-z0-9_-]+-\d+\.\d+\.\d+(?:\+[a-z0-9.-]+)?)[\\/]", binary)
                native_paths = sorted({path.decode("ascii") for path in paths})
            for name in sorted(wheel.namelist()):
                basename = PurePosixPath(name).name.lower()
                if not basename.startswith(("license", "licence", "thirdpartynotice", "notice", "copying", "copyright")):
                    continue
                if wheel.getinfo(name).is_dir():
                    continue
                data = wheel.read(name)
                if (runtime / "packages" / name).read_bytes() != data:
                    raise ValueError(f"Installed notice differs: {name}")
                notices.append(name)
        report[requirement] = notices
    for package in (
        "aho-corasick-1.1.3",
        "anstream-0.6.20",
        "anstyle-1.0.11",
        "anstyle-parse-0.2.7",
        "base64-0.13.1",
        "compact_str-0.9.0",
        "console-0.15.11",
        "crossbeam-deque-0.8.6",
        "crossbeam-epoch-0.9.18",
        "dary_heap-0.3.8",
        "env_filter-0.1.3",
        "env_logger-0.11.8",
        "futures-channel-0.3.31",
        "indicatif-0.17.11",
        "itertools-0.14.0",
        "jiff-0.2.15",
        "memchr-2.7.5",
        "ndarray-0.16.1",
        "numpy-0.25.0",
        "once_cell-1.21.3",
        "onig-6.5.1",
        "rayon-1.11.0",
        "rayon-core-1.13.0",
        "regex-1.11.2",
        "regex-automata-0.4.10",
        "regex-syntax-0.8.6",
        "serde-1.0.225",
        "serde_core-1.0.225",
        "serde_json-1.0.145",
        "smallvec-1.15.1",
        "spm_precompiled-0.1.4",
        "unicode-normalization-alignments-0.1.12",
        "unicode-segmentation-1.12.0",
    ):
        if package not in native_paths:
            raise ValueError(f"Missing expected {package} source path in qualified tokenizers extension")
    for name, expected in TOKENIZERS_NOTICES.items():
        if sha256(HERE / "notices" / "tokenizers-0.22.1" / name) != expected:
            raise ValueError(f"Upstream notice differs: {name}")
    return {
        "verified_model_artifacts": artifacts,
        "installed_notice_files": report,
        "tokenizers_native_path_evidence": native_paths,
        "supplemental_tokenizers_notices": TOKENIZERS_NOTICES,
        "cargo_notice_inventory": cargo_notice_inventory(
            HERE / "notices" / "tokenizers-0.22.1" / "windows-cargo-tree.txt", native_paths
        ),
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("qualification_root", type=Path)
    print(json.dumps(audit(parser.parse_args().qualification_root), indent=2))
