use crate::platform::bitmap::Bitmap;
use std::{ffi::c_void, ptr::null_mut, time::Duration};
use windows::{
    core::Interface,
    Graphics::{
        Capture::{
            Direct3D11CaptureFrame, Direct3D11CaptureFramePool, GraphicsCaptureItem,
            GraphicsCaptureSession,
        },
        DirectX::{
            Direct3D11::{IDirect3DDevice, IDirect3DSurface},
            DirectXPixelFormat,
        },
        SizeInt32,
    },
    Win32::{
        Foundation::HWND,
        Graphics::{
            Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_FEATURE_LEVEL_10_0, D3D_FEATURE_LEVEL_11_0},
            Direct3D11::{
                D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D,
                D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAP_READ,
                D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
            },
            Dxgi::{Common::DXGI_SAMPLE_DESC, IDXGIAdapter, IDXGIDevice},
        },
        System::WinRT::{
            Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess},
            Graphics::Capture::IGraphicsCaptureItemInterop,
        },
    },
};
use windows_sys::Win32::{
    Foundation::HWND as SYS_HWND,
    UI::WindowsAndMessaging::{GetWindowThreadProcessId, IsWindow},
};

pub struct WindowCapturer {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    winrt_device: IDirect3DDevice,
    pool: Direct3D11CaptureFramePool,
    size: SizeInt32,
    staging: Option<(u32, u32, ID3D11Texture2D)>,
    has_frame: bool,
    _item: GraphicsCaptureItem,
    _session: GraphicsCaptureSession,
}

fn verify_window(hwnd: u64) -> bool {
    let raw = hwnd as SYS_HWND;
    if hwnd == 0 || unsafe { IsWindow(raw) } == 0 {
        return false;
    }
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(raw, &mut pid) };
    pid != std::process::id()
}

impl WindowCapturer {
    pub fn new(hwnd: u64, cursor: bool) -> Result<Self, String> {
        if !verify_window(hwnd) {
            return Err("invalid window".into());
        }
        unsafe { Self::create(hwnd, cursor) }.map_err(|e| e.message().to_owned())
    }

    unsafe fn create(hwnd: u64, cursor: bool) -> windows::core::Result<Self> {
        let mut device: Option<ID3D11Device> = None;
        let mut context: Option<ID3D11DeviceContext> = None;
        let levels = [D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_10_0];
        D3D11CreateDevice(
            None::<&IDXGIAdapter>,
            D3D_DRIVER_TYPE_HARDWARE,
            windows::Win32::Foundation::HMODULE(null_mut()),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            Some(&levels),
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut context),
        )?;
        let device = device.ok_or_else(windows::core::Error::from_win32)?;
        let context = context.ok_or_else(windows::core::Error::from_win32)?;
        let dxgi: IDXGIDevice = device.cast()?;
        let winrt_device: IDirect3DDevice = CreateDirect3D11DeviceFromDXGIDevice(&dxgi)?.cast()?;
        let interop: IGraphicsCaptureItemInterop =
            windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?;
        let item: GraphicsCaptureItem = interop.CreateForWindow(HWND(hwnd as *mut c_void))?;
        let size = item.Size()?;
        if size.Width < 1 || size.Height < 1 {
            return Err(windows::core::Error::from_win32());
        }
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
            &winrt_device,
            DirectXPixelFormat::B8G8R8A8UIntNormalized,
            2,
            size,
        )?;
        let session = pool.CreateCaptureSession(&item)?;
        session.SetIsCursorCaptureEnabled(cursor)?;
        session.StartCapture()?;
        Ok(Self {
            device,
            context,
            winrt_device,
            pool,
            size,
            staging: None,
            has_frame: false,
            _item: item,
            _session: session,
        })
    }

    /// Copies the latest frame into `frame`; the first call waits for the
    /// first frame, later calls keep the previous pixels when the window is
    /// static. Returns false when no frame can be captured.
    pub fn grab(&mut self, frame: &mut Bitmap) -> bool {
        for _ in 0..200 {
            let Ok(captured) = self.pool.TryGetNextFrame() else {
                if self.has_frame {
                    return true;
                }
                std::thread::sleep(Duration::from_millis(5));
                continue;
            };
            let ok = self.copy(&captured, frame);
            let _ = captured.Close();
            if !ok {
                return false;
            }
            self.has_frame = true;
            return true;
        }
        self.has_frame
    }

    fn copy(&mut self, captured: &Direct3D11CaptureFrame, frame: &mut Bitmap) -> bool {
        let content = captured.ContentSize().ok().filter(|c| {
            c.Width > 0
                && c.Height > 0
                && (c.Width != self.size.Width || c.Height != self.size.Height)
        });
        if let Some(content) = content {
            let recreated = self
                .pool
                .Recreate(
                    &self.winrt_device,
                    DirectXPixelFormat::B8G8R8A8UIntNormalized,
                    2,
                    content,
                )
                .is_ok();
            self.size = if recreated { content } else { self.size };
        }
        let Ok(surface) = captured.Surface() else {
            return false;
        };
        self.copy_surface(&surface, frame)
    }

    fn copy_surface(&mut self, surface: &IDirect3DSurface, frame: &mut Bitmap) -> bool {
        let Ok(access) = surface.cast::<IDirect3DDxgiInterfaceAccess>() else {
            return false;
        };
        let Ok(texture) = (unsafe { access.GetInterface::<ID3D11Texture2D>() }) else {
            return false;
        };
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        unsafe { texture.GetDesc(&mut desc) };
        if desc.Width < 1 || desc.Height < 1 {
            return false;
        }
        if self.staging.as_ref().map(|(w, h, _)| (*w, *h)) != Some((desc.Width, desc.Height)) {
            let staging_desc = D3D11_TEXTURE2D_DESC {
                Width: desc.Width,
                Height: desc.Height,
                MipLevels: 1,
                ArraySize: 1,
                Format: desc.Format,
                SampleDesc: DXGI_SAMPLE_DESC {
                    Count: 1,
                    Quality: 0,
                },
                Usage: D3D11_USAGE_STAGING,
                BindFlags: 0,
                CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
                MiscFlags: 0,
            };
            let mut staging: Option<ID3D11Texture2D> = None;
            if unsafe {
                self.device
                    .CreateTexture2D(&staging_desc, None, Some(&mut staging))
            }
            .is_err()
            {
                return false;
            }
            let Some(staging) = staging else {
                return false;
            };
            self.staging = Some((desc.Width, desc.Height, staging));
        }
        let Some((_, _, staging)) = &self.staging else {
            return false;
        };
        unsafe { self.context.CopyResource(staging, &texture) };
        let mut mapped = windows::Win32::Graphics::Direct3D11::D3D11_MAPPED_SUBRESOURCE::default();
        if unsafe {
            self.context
                .Map(staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))
        }
        .is_err()
        {
            return false;
        }
        let (dw, dh) = frame.size();
        let copied = blit_frame(
            mapped.pData.cast::<u32>(),
            mapped.RowPitch as usize,
            desc.Width as i32,
            desc.Height as i32,
            frame.pixels(),
            dw,
            dh,
        );
        unsafe { self.context.Unmap(staging, 0) };
        copied
    }
}

fn blit_frame(
    src: *const u32,
    pitch: usize,
    sw: i32,
    sh: i32,
    dst: &mut [u32],
    dw: i32,
    dh: i32,
) -> bool {
    if src.is_null() || sw < 1 || sh < 1 || dw < 1 || dh < 1 {
        return false;
    }
    if dst.len() < dw as usize * dh as usize || pitch < sw as usize * 4 {
        return false;
    }
    let opaque = u32::MAX << 24;
    unsafe {
        for y in 0..dh as usize {
            let sy = (y as u64 * sh as u64 / dh as u64) as usize;
            let row = src.cast::<u8>().add(sy * pitch).cast::<u32>();
            let out = dst.as_mut_ptr().add(y * dw as usize);
            if sw == dw && sh == dh {
                std::ptr::copy_nonoverlapping(row, out, dw as usize);
                for x in 0..dw as usize {
                    *out.add(x) |= opaque;
                }
            } else {
                for x in 0..dw as usize {
                    let sx = (x as u64 * sw as u64 / dw as u64) as usize;
                    *out.add(x) = *row.add(sx) | opaque;
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_capturer_rejects_invalid_handle() {
        assert!(WindowCapturer::new(0, false).is_err());
        assert!(WindowCapturer::new(1, false).is_err());
    }

    #[test]
    fn blit_frame_scales_and_forces_opaque_alpha() {
        let opaque = u32::MAX << 24;
        let src = [0x0011_2233u32, 0x0044_5566, 0x0077_8899, 0x00AA_BBCC];
        let mut dst = [0u32; 4];
        assert!(blit_frame(src.as_ptr(), 8, 2, 2, &mut dst, 2, 2));
        assert_eq!(
            dst,
            [
                opaque | 0x0011_2233,
                opaque | 0x0044_5566,
                opaque | 0x0077_8899,
                opaque | 0x00AA_BBCC
            ]
        );
        let mut big = [0u32; 16];
        assert!(blit_frame(src.as_ptr(), 8, 2, 2, &mut big, 4, 4));
        assert_eq!(big[0], opaque | 0x0011_2233);
        assert_eq!(big[15], opaque | 0x00AA_BBCC);
        assert_eq!(big[5], opaque | 0x0011_2233);
        assert!(!blit_frame(std::ptr::null(), 8, 2, 2, &mut dst, 2, 2));
        assert!(!blit_frame(src.as_ptr(), 4, 2, 2, &mut dst, 2, 2));
    }
}
