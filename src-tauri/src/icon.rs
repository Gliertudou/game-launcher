use std::path::Path;

fn md5_hex(input: &str) -> String {
    let digest = md5::compute(input.as_bytes());
    format!("{:x}", digest)
}

macro_rules! gdi_free {
    ($e:expr) => {
        let _ = $e;
    };
}

#[cfg(target_os = "windows")]
pub fn extract_icon_native(
    exe_path: &str,
    save_dir: &Path,
    game_name: &str,
) -> Result<String, String> {
    use std::ptr;
    use windows::Win32::{
        Foundation::HINSTANCE,
        Graphics::Gdi::{
            CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, SelectObject, BITMAPINFO,
            BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
        },
        UI::Shell::ExtractAssociatedIconW,
        UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, ICONINFO},
    };

    if !Path::new(exe_path).exists() {
        return Err(format!("可执行文件不存在: {}", exe_path));
    }

    std::fs::create_dir_all(save_dir).map_err(|e| format!("创建图标目录失败: {}", e))?;

    let mut icon_path_buf = [0u16; 128];
    let exe_wide: Vec<u16> = exe_path.encode_utf16().collect();
    let copy_len = exe_wide.len().min(127);
    icon_path_buf[..copy_len].copy_from_slice(&exe_wide[..copy_len]);

    let mut icon_index: u16 = 0;

    let hicon = unsafe {
        ExtractAssociatedIconW(
            HINSTANCE(ptr::null_mut()),
            &mut icon_path_buf,
            &mut icon_index as *mut u16,
        )
    };

    if hicon.is_invalid() || hicon.0.is_null() {
        return Err("ExtractAssociatedIconW 返回空句柄".to_string());
    }

    let result = (|| -> Result<String, String> {
        let mut icon_info = ICONINFO::default();
        let ok = unsafe { GetIconInfo(hicon, &mut icon_info) };
        if ok.is_err() {
            return Err("GetIconInfo 失败".to_string());
        }

        let has_alpha = !icon_info.hbmColor.is_invalid() && !icon_info.hbmColor.0.is_null();

        let (width, height, pixels) = if has_alpha {
            let hdc = unsafe { CreateCompatibleDC(None) };
            if hdc.is_invalid() {
                unsafe {
                    gdi_free!(DeleteObject(icon_info.hbmColor));
                    gdi_free!(DeleteObject(icon_info.hbmMask));
                }
                return Err("CreateCompatibleDC 失败".to_string());
            }

            let old_bmp = unsafe { SelectObject(hdc, icon_info.hbmColor) };

            let mut header_only = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    ..Default::default()
                },
                ..Default::default()
            };

            let ok = unsafe {
                GetDIBits(
                    hdc,
                    icon_info.hbmColor,
                    0,
                    0,
                    None,
                    &mut header_only,
                    DIB_RGB_COLORS,
                )
            };
            if ok == 0 {
                unsafe {
                    gdi_free!(SelectObject(hdc, old_bmp));
                    gdi_free!(DeleteDC(hdc));
                    gdi_free!(DeleteObject(icon_info.hbmColor));
                    gdi_free!(DeleteObject(icon_info.hbmMask));
                }
                return Err("GetDIBits 获取位图信息失败".to_string());
            }

            let w = header_only.bmiHeader.biWidth.abs() as u32;
            let h = header_only.bmiHeader.biHeight.abs() as u32;

            let mut bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w as i32,
                    biHeight: -(h as i32),
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };

            let row_bytes = w * 4;
            let buf_size = (row_bytes * h) as usize;
            let mut pixel_buf: Vec<u8> = vec![0u8; buf_size];

            let ok = unsafe {
                GetDIBits(
                    hdc,
                    icon_info.hbmColor,
                    0,
                    h,
                    Some(pixel_buf.as_mut_ptr() as *mut _),
                    &mut bmi,
                    DIB_RGB_COLORS,
                )
            };

            unsafe {
                gdi_free!(SelectObject(hdc, old_bmp));
                gdi_free!(DeleteDC(hdc));
            }

            if ok == 0 {
                unsafe {
                    gdi_free!(DeleteObject(icon_info.hbmColor));
                    gdi_free!(DeleteObject(icon_info.hbmMask));
                }
                return Err("GetDIBits 获取像素数据失败".to_string());
            }

            let mut rgba = Vec::with_capacity((w * h * 4) as usize);
            for y in 0..h {
                for x in 0..w {
                    let offset = (y * row_bytes + x * 4) as usize;
                    let b = pixel_buf[offset];
                    let g = pixel_buf[offset + 1];
                    let r = pixel_buf[offset + 2];
                    let a = pixel_buf[offset + 3];
                    rgba.push(r);
                    rgba.push(g);
                    rgba.push(b);
                    rgba.push(a);
                }
            }

            unsafe {
                gdi_free!(DeleteObject(icon_info.hbmColor));
                gdi_free!(DeleteObject(icon_info.hbmMask));
            }

            (w, h, rgba)
        } else {
            let mask = if icon_info.hbmMask.is_invalid() || icon_info.hbmMask.0.is_null() {
                unsafe {
                    gdi_free!(DeleteObject(icon_info.hbmMask));
                }
                return Err("图标无颜色位图且无遮罩位图".to_string());
            } else {
                icon_info.hbmMask
            };

            let hdc = unsafe { CreateCompatibleDC(None) };
            if hdc.is_invalid() {
                unsafe {
                    gdi_free!(DeleteObject(mask));
                }
                return Err("CreateCompatibleDC 失败".to_string());
            }

            let old_bmp = unsafe { SelectObject(hdc, mask) };

            let mut header_only = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    ..Default::default()
                },
                ..Default::default()
            };

            let ok = unsafe { GetDIBits(hdc, mask, 0, 0, None, &mut header_only, DIB_RGB_COLORS) };
            if ok == 0 {
                unsafe {
                    gdi_free!(SelectObject(hdc, old_bmp));
                    gdi_free!(DeleteDC(hdc));
                    gdi_free!(DeleteObject(mask));
                }
                return Err("GetDIBits 获取遮罩信息失败".to_string());
            }

            let w = header_only.bmiHeader.biWidth.abs() as u32;
            let h = header_only.bmiHeader.biHeight.abs() as u32 / 2;

            let mut bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w as i32,
                    biHeight: -(h as i32),
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };

            let row_bytes = w * 4;
            let buf_size = (row_bytes * h) as usize;
            let mut pixel_buf: Vec<u8> = vec![0u8; buf_size];

            let ok = unsafe {
                GetDIBits(
                    hdc,
                    mask,
                    0,
                    h,
                    Some(pixel_buf.as_mut_ptr() as *mut _),
                    &mut bmi,
                    DIB_RGB_COLORS,
                )
            };

            unsafe {
                gdi_free!(SelectObject(hdc, old_bmp));
                gdi_free!(DeleteDC(hdc));
                gdi_free!(DeleteObject(mask));
            }

            if ok == 0 {
                return Err("GetDIBits 获取遮罩像素失败".to_string());
            }

            let mut rgba = Vec::with_capacity((w * h * 4) as usize);
            for y in 0..h {
                for x in 0..w {
                    let offset = (y * row_bytes + x * 4) as usize;
                    let b = pixel_buf[offset];
                    let g = pixel_buf[offset + 1];
                    let r = pixel_buf[offset + 2];
                    let _a = pixel_buf[offset + 3];
                    let is_white = r > 128 && g > 128 && b > 128;
                    let alpha: u8 = if is_white { 0 } else { 255 };
                    rgba.push(if is_white { 0 } else { r });
                    rgba.push(if is_white { 0 } else { g });
                    rgba.push(if is_white { 0 } else { b });
                    rgba.push(alpha);
                }
            }

            (w, h, rgba)
        };

        let mut img =
            image::RgbaImage::from_raw(width, height, pixels).ok_or("创建图像缓冲区失败")?;

        for pixel in img.pixels_mut() {
            let a = pixel[3] as u32;
            if a > 0 && a < 255 {
                pixel[0] = ((pixel[0] as u32 * 255 + a / 2) / a).min(255) as u8;
                pixel[1] = ((pixel[1] as u32 * 255 + a / 2) / a).min(255) as u8;
                pixel[2] = ((pixel[2] as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }

        let resized = image::imageops::resize(&img, 64, 64, image::imageops::FilterType::Lanczos3);

        let file_name = format!("{}.png", md5_hex(game_name));
        let output_path = save_dir.join(&file_name);
        let output_path_str = output_path.to_str().ok_or("图标路径转换失败")?.to_string();

        resized
            .save_with_format(&output_path, image::ImageFormat::Png)
            .map_err(|e| format!("保存 PNG 失败: {}", e))?;

        Ok(output_path_str)
    })();

    unsafe {
        gdi_free!(DestroyIcon(hicon));
    }

    result
}

#[cfg(not(target_os = "windows"))]
pub fn extract_icon_native(
    _exe_path: &str,
    _save_dir: &Path,
    _game_name: &str,
) -> Result<String, String> {
    Err("原生图标提取仅支持 Windows 平台".to_string())
}

fn to_utf16le(s: &str) -> Vec<u8> {
    s.encode_utf16().flat_map(|c| c.to_le_bytes()).collect()
}

fn base64_encode(data: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::new();
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        result.push(ALPHABET[((triple >> 18) & 0x3F) as usize] as char);
        result.push(ALPHABET[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            result.push(ALPHABET[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }
        if chunk.len() > 2 {
            result.push(ALPHABET[(triple & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }
    }
    result
}

pub fn extract_icon_powershell(
    exe_path: &str,
    icon_dir: &Path,
    game_name: &str,
) -> Result<String, String> {
    if !Path::new(exe_path).exists() {
        return Err(format!("可执行文件不存在: {}", exe_path));
    }

    std::fs::create_dir_all(icon_dir).map_err(|e| format!("创建图标目录失败: {}", e))?;

    let file_name = format!("{}.png", md5_hex(game_name));
    let output_path = icon_dir.join(&file_name);
    let output_path_str = output_path.to_str().ok_or("图标路径转换失败")?;

    let escaped_exe = exe_path.replace("'", "''");
    let escaped_output = output_path_str.replace("'", "''");

    let script = format!(
        r#"
Add-Type -AssemblyName System.Drawing
$exePath = '{exe}'
$outPath = '{out}'
if (-not (Test-Path $exePath)) {{
    Write-Error 'Exe file not found'
    exit 1
}}
$icon = [System.Drawing.Icon]::ExtractAssociatedIcon($exePath)
if ($null -eq $icon) {{
    Write-Error 'Failed to extract icon'
    exit 1
}}
$srcBmp = $icon.ToBitmap()
$dstBmp = New-Object System.Drawing.Bitmap(64, 64)
$g = [System.Drawing.Graphics]::FromImage($dstBmp)
$g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
$g.DrawImage($srcBmp, 0, 0, 64, 64)
$g.Dispose()
$dstBmp.Save($outPath, [System.Drawing.Imaging.ImageFormat]::Png)
$dstBmp.Dispose()
$srcBmp.Dispose()
$icon.Dispose()
"#,
        exe = escaped_exe,
        out = escaped_output
    );

    let encoded = base64_encode(&to_utf16le(&script));

    let output = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            &encoded,
        ])
        .output()
        .map_err(|e| format!("PowerShell 执行失败: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("图标提取失败: {}", stderr));
    }

    if !output_path.exists() {
        return Err("图标文件未生成".to_string());
    }

    Ok(output_path_str.to_string())
}

pub fn extract_icon(exe_path: &str, save_dir: &Path, game_name: &str) -> Result<String, String> {
    match extract_icon_native(exe_path, save_dir, game_name) {
        Ok(path) => Ok(path),
        Err(native_err) => match extract_icon_powershell(exe_path, save_dir, game_name) {
            Ok(path) => Ok(path),
            Err(ps_err) => Err(format!(
                "原生提取失败: {}；PowerShell 后备也失败: {}",
                native_err, ps_err
            )),
        },
    }
}
