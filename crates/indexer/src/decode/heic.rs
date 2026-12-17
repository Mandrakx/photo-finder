//! ABI C de libheif 1.19, chargée uniquement pour les HEIC.
//! Aucun chemin de photo ne traverse cette frontière.
use super::{DecodeError, DynamicImage, MAX_DIMENSION, PIXEL_BUDGET};
use std::ffi::{c_int, c_void};
use std::ptr::null_mut;
use std::sync::LazyLock;
use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32,
};

type Ptr = *mut c_void;
#[repr(C)]
struct Error {
    code: c_int,
    subcode: c_int,
    message: *const u8,
}

impl Error {
    fn check(self) -> Result<(), DecodeError> {
        match self.code {
            0 => Ok(()),
            3 | 4 => Err(DecodeError::Unsupported),
            6 => Err(DecodeError::LimitExceeded),
            _ => Err(DecodeError::InvalidImage),
        }
    }
}

// Tous les symboles sont obligatoires. La DLL reste chargée pendant la vie du processus.
macro_rules! api {
    ($($name:ident : $signature:ty),+ $(,)?) => {
        struct Api { $($name: $signature),+ }
        fn load() -> Option<Api> {
            // Le dossier des photos, le répertoire courant et PATH sont exclus.
            if std::env::var_os("LIBHEIF_PLUGIN_PATH").is_some() { return None; }
            let path: Vec<u16> = r"C:\Program Files\GIMP 3\bin\libheif.dll"
                .encode_utf16().chain([0]).collect();
            // SAFETY: chemin absolu UTF-16 terminé par zéro, signatures de heif.h.
            unsafe {
                let module = LoadLibraryExW(path.as_ptr(), null_mut(),
                    LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32);
                if module.is_null() { return None; }
                let api = Api {
                    $($name: std::mem::transmute::<unsafe extern "system" fn() -> isize, $signature>(
                        GetProcAddress(module, concat!("heif_", stringify!($name), "\0").as_ptr())?
                    )),+
                };
                if (api.get_version_number_major)() != 1 || (api.get_version_number_minor)() < 19
                    || (api.have_decoder_for_format)(1) == 0 { return None; }
                Some(api)
            }
        }
    }
}
api! {
    get_version_number_major: unsafe extern "C" fn() -> c_int,
    get_version_number_minor: unsafe extern "C" fn() -> c_int,
    have_decoder_for_format: unsafe extern "C" fn(c_int) -> c_int,
    context_alloc: unsafe extern "C" fn() -> Ptr,
    context_free: unsafe extern "C" fn(Ptr),
    context_set_maximum_image_size_limit: unsafe extern "C" fn(Ptr,c_int),
    context_set_max_decoding_threads: unsafe extern "C" fn(Ptr,c_int),
    context_read_from_memory_without_copy: unsafe extern "C" fn(Ptr,*const u8,usize,Ptr) -> Error,
    context_get_primary_image_handle: unsafe extern "C" fn(Ptr,*mut Ptr) -> Error,
    image_handle_release: unsafe extern "C" fn(Ptr),
    image_handle_get_width: unsafe extern "C" fn(Ptr) -> c_int,
    image_handle_get_height: unsafe extern "C" fn(Ptr) -> c_int,
    image_handle_get_ispe_width: unsafe extern "C" fn(Ptr) -> c_int,
    image_handle_get_ispe_height: unsafe extern "C" fn(Ptr) -> c_int,
    decode_image: unsafe extern "C" fn(Ptr,*mut Ptr,c_int,c_int,Ptr) -> Error,
    image_scale_image: unsafe extern "C" fn(Ptr,*mut Ptr,c_int,c_int,Ptr) -> Error,
    image_release: unsafe extern "C" fn(Ptr),
    image_get_width: unsafe extern "C" fn(Ptr,c_int) -> c_int,
    image_get_height: unsafe extern "C" fn(Ptr,c_int) -> c_int,
    image_get_plane_readonly: unsafe extern "C" fn(Ptr,c_int,*mut c_int) -> *const u8,
}

struct Owned(Ptr, unsafe extern "C" fn(Ptr));
impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: chaque objet possède sa fonction de libération, une seule fois.
        if !self.0.is_null() {
            unsafe { (self.1)(self.0) }
        }
    }
}

// Un décodage complet réserve notamment les deux plans RGB. Pour un grand
// aperçu, libheif réduit le plan avant toute copie vers Rust. Réserver 8 octets
// par pixel source et deux plans RGB réduits, toujours dans le même budget.
fn dimensions(w: i32, h: i32, edge: Option<u32>) -> Result<(u32, u32), DecodeError> {
    if w <= 0 || h <= 0 {
        return Err(DecodeError::InvalidImage);
    }
    let (w, h) = (w as u32, h as u32);
    if w.max(h) > MAX_DIMENSION {
        return Err(DecodeError::LimitExceeded);
    }
    let pixels = u64::from(w) * u64::from(h);
    if pixels > PIXEL_BUDGET / 10 {
        let edge = edge.ok_or(DecodeError::LimitExceeded)?;
        let (small_w, small_h) = reduced_dimensions(w, h, edge);
        if pixels * 8 + u64::from(small_w) * u64::from(small_h) * 6 > PIXEL_BUDGET {
            return Err(DecodeError::LimitExceeded);
        }
    }
    Ok((w, h))
}

fn reduced_dimensions(w: u32, h: u32, edge: u32) -> (u32, u32) {
    // Conserver deux échantillons par axe pour le filtre final de la galerie.
    let max = w.max(h);
    let target = max.min(edge * 2);
    let scaled = |n: u32| ((n * target + max / 2) / max).max(1);
    (scaled(w), scaled(h))
}

static API: LazyLock<Option<Api>> = LazyLock::new(load);

pub fn heic_available() -> bool {
    API.is_some()
}

pub(super) fn decode(bytes: &[u8], edge: Option<u32>) -> Result<DynamicImage, DecodeError> {
    let api = API.as_ref().ok_or(DecodeError::Unsupported)?;
    const RGB: i32 = 1;
    const INTERLEAVED_RGB: i32 = 10;
    const CHANNEL: i32 = 10;
    // SAFETY: le flux emprunté vit plus longtemps que le contexte. Libération en
    // ordre inverse. Les plans restent valides jusqu'à la destruction de l'image.
    unsafe {
        let ctx = Owned((api.context_alloc)(), api.context_free);
        if ctx.0.is_null() {
            return Err(DecodeError::LimitExceeded);
        }
        (api.context_set_maximum_image_size_limit)(ctx.0, MAX_DIMENSION as i32);
        (api.context_set_max_decoding_threads)(ctx.0, 2);
        (api.context_read_from_memory_without_copy)(ctx.0, bytes.as_ptr(), bytes.len(), null_mut())
            .check()?;
        let mut handle = Owned(null_mut(), api.image_handle_release);
        (api.context_get_primary_image_handle)(ctx.0, &mut handle.0).check()?;
        if handle.0.is_null() {
            return Err(DecodeError::InvalidImage);
        }
        dimensions(
            (api.image_handle_get_ispe_width)(handle.0),
            (api.image_handle_get_ispe_height)(handle.0),
            edge,
        )?;
        dimensions(
            (api.image_handle_get_width)(handle.0),
            (api.image_handle_get_height)(handle.0),
            edge,
        )?;
        // Options par défaut de libheif : appliquer irot, imir et clap une seule fois.
        let mut image = Owned(null_mut(), api.image_release);
        (api.decode_image)(handle.0, &mut image.0, RGB, INTERLEAVED_RGB, null_mut()).check()?;
        if image.0.is_null() {
            return Err(DecodeError::InvalidImage);
        }
        let (mut w, mut h) = dimensions(
            (api.image_get_width)(image.0, CHANNEL),
            (api.image_get_height)(image.0, CHANNEL),
            edge,
        )?;
        if u64::from(w) * u64::from(h) > PIXEL_BUDGET / 10 {
            let (width, height) = reduced_dimensions(w, h, edge.ok_or(DecodeError::LimitExceeded)?);
            let mut scaled = Owned(null_mut(), api.image_release);
            (api.image_scale_image)(
                image.0,
                &mut scaled.0,
                width as i32,
                height as i32,
                null_mut(),
            )
            .check()?;
            if scaled.0.is_null()
                || (api.image_get_width)(scaled.0, CHANNEL) != width as i32
                || (api.image_get_height)(scaled.0, CHANNEL) != height as i32
            {
                return Err(DecodeError::InvalidImage);
            }
            image = scaled;
            (w, h) = (width, height);
        }
        let mut stride = 0;
        let pixels = (api.image_get_plane_readonly)(image.0, CHANNEL, &mut stride);
        let row = w as usize * 3;
        if pixels.is_null() || stride < row as i32 || stride as u64 * u64::from(h) > PIXEL_BUDGET {
            return Err(DecodeError::InvalidImage);
        }
        let mut data = Vec::new();
        data.try_reserve_exact(row * h as usize)
            .map_err(|_| DecodeError::LimitExceeded)?;
        for y in 0..h as usize {
            data.extend_from_slice(std::slice::from_raw_parts(
                pixels.add(y * stride as usize),
                row,
            ));
        }
        image::RgbImage::from_raw(w, h, data)
            .map(DynamicImage::ImageRgb8)
            .ok_or(DecodeError::InvalidImage)
    }
}

#[test]
fn rejects_invalid_or_oversized_planes() {
    assert_eq!(dimensions(0, 100, None), Err(DecodeError::InvalidImage));
    assert_eq!(
        dimensions(32768, 32768, Some(320)),
        Err(DecodeError::LimitExceeded)
    );
}

#[test]
fn panorama_fits_only_with_bounded_rendering() {
    assert_eq!(
        dimensions(14002, 3858, None),
        Err(DecodeError::LimitExceeded)
    );
    assert_eq!(dimensions(14002, 3858, Some(1600)), Ok((14002, 3858)));
    assert_eq!(reduced_dimensions(14002, 3858, 1600), (3200, 882));
    assert_eq!(reduced_dimensions(3858, 14002, 320), (176, 640));
    assert_eq!(
        dimensions(16000, 6000, Some(320)),
        Err(DecodeError::LimitExceeded)
    );
}
