use tiny_skia::Pixmap;

pub fn update_layered_window_from_pixmap(
    hwnd: windows::Win32::Foundation::HWND,
    pixmap: &Pixmap,
    x: i32,
    y: i32,
) -> bool {
    update_layered_window_from_pixmap_alpha(hwnd, pixmap, x, y, 255)
}

pub fn update_layered_window_from_pixmap_alpha(
    hwnd: windows::Win32::Foundation::HWND,
    pixmap: &Pixmap,
    x: i32,
    y: i32,
    alpha: u8,
) -> bool {
    use std::ffi::c_void;
    use windows::Win32::Foundation::{POINT, SIZE};
    use windows::Win32::Graphics::Gdi::{
        CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, SelectObject, AC_SRC_ALPHA,
        AC_SRC_OVER, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HDC,
    };
    use windows::Win32::UI::WindowsAndMessaging::{UpdateLayeredWindow, ULW_ALPHA};

    let w = pixmap.width() as i32;
    let h = pixmap.height() as i32;
    if w <= 0 || h <= 0 {
        return false;
    }

    // The private DC owns the selection, never the original stock bitmap.
    struct Surface {
        dc: HDC,
        bitmap: Option<windows::Win32::Graphics::Gdi::HBITMAP>,
        previous: Option<windows::Win32::Graphics::Gdi::HGDIOBJ>,
    }
    impl Drop for Surface {
        fn drop(&mut self) {
            // SAFETY: this guard uniquely owns the compatible DC and optional DIB.
            // Destroy the DC before deleting the bitmap even if restoration failed.
            unsafe {
                if let Some(previous) = self.previous {
                    SelectObject(self.dc, previous);
                }
                let _ = DeleteDC(self.dc);
                if let Some(bitmap) = self.bitmap {
                    let _ = DeleteObject(bitmap);
                }
            }
        }
    }

    // SAFETY: the UI thread lends hwnd for this call. A top-down 32-bit DIB
    // has exactly four bytes per pixel and no row padding. Its exclusive CPU
    // slice ends before GDI uses the bitmap. All pointers stay within this call.
    unsafe {
        let hdc_mem = CreateCompatibleDC(HDC::default());
        if hdc_mem.is_invalid() {
            return false;
        }

        let mut surface = Surface {
            dc: hdc_mem,
            bitmap: None,
            previous: None,
        };
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        let mut bits: *mut c_void = std::ptr::null_mut();
        let Ok(hbmp) = CreateDIBSection(hdc_mem, &bmi, DIB_RGB_COLORS, &mut bits, None, 0) else {
            return false;
        };

        surface.bitmap = Some(hbmp);
        if bits.is_null() {
            return false;
        }
        {
            let src = pixmap.data();
            let dst = std::slice::from_raw_parts_mut(bits as *mut u8, src.len());
            for (s, d) in src
                .as_chunks::<4>()
                .0
                .iter()
                .zip(dst.as_chunks_mut::<4>().0)
            {
                d[0] = s[2];
                d[1] = s[1];
                d[2] = s[0];
                d[3] = s[3];
            }
        }

        let old = SelectObject(hdc_mem, hbmp);
        if old.is_invalid() {
            return false;
        }
        surface.previous = Some(old);
        let pt_dst = POINT { x, y };
        let size = SIZE { cx: w, cy: h };
        let pt_src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: alpha,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };

        UpdateLayeredWindow(
            hwnd,
            HDC::default(),
            Some(&pt_dst),
            Some(&size),
            hdc_mem,
            Some(&pt_src),
            windows::Win32::Foundation::COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        )
        .is_ok()
    }
}
