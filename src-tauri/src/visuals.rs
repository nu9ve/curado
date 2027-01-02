use curado_audio::{visual::VisualAnalyzer, EngineHandle};

#[derive(serde::Deserialize)]
#[repr(C)]
pub struct View {
    // Fractions of the webview bounds, including the part clipped by scrolling.
    rect: [f32; 4],
    clip: [f32; 2],
    camera: [f32; 2],
    scene: u32,
    palette: u32,
    speed: f32,
    glow: f32,
    sensitivity: f32,
    visible: u32,
    // 0 follows geometry immediately, 1..4 select an animated anchor.
    anchor: u32,
}

impl View {
    fn valid(&self) -> bool {
        let [x, y, w, h] = self.rect;
        let [top, bottom] = self.clip;
        self.scene < 10
            && self.palette < 4
            && self.visible <= 1
            && self.anchor <= 4
            && self.camera.iter().all(|v| (-2.0..=2.0).contains(v))
            && (0.0..=2.0).contains(&self.speed)
            && (0.0..=2.0).contains(&self.glow)
            && (0.0..=3.0).contains(&self.sensitivity)
            && (0.0..=1.0).contains(&x)
            && (0.0..=1.0).contains(&w)
            && x + w <= 1.001
            && (0.0..=2.0).contains(&h)
            && top >= 0.
            && bottom >= 0.
            && top + bottom <= h
            && y + top >= -0.001
            && y + h - bottom <= 1.001
    }
}

#[cfg(target_os = "macos")]
extern "C" {
    fn curado_visual_view(
        webview: *mut std::ffi::c_void,
        view: &View,
        source: *const u8,
        length: usize,
    ) -> i32;
    fn curado_visual_audio(frame: &[f32; 96]);
    fn curado_visual_requested() -> i32;
}

pub fn requested() -> bool {
    #[cfg(target_os = "macos")]
    // Only the native draw loop renews the capture request.
    unsafe {
        curado_visual_requested() != 0
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

pub async fn present(webview: tauri::Webview, view: View) -> Result<i32, String> {
    if webview.label() != "main" || !view.valid() {
        return Err("Vista de visuales inválida".into());
    }
    #[cfg(target_os = "macos")]
    {
        const SOURCE: &[u8] = include_bytes!("../native/CuradoVisuals.metal");
        let (tx, mut rx) = tauri::async_runtime::channel(1);
        webview
            .with_webview(move |platform| {
                // AppKit only on the main thread. Native copies the settings and shader source.
                let status = unsafe {
                    curado_visual_view(platform.inner(), &view, SOURCE.as_ptr(), SOURCE.len())
                };
                let _ = tx.try_send(status);
            })
            .map_err(|e| e.to_string())?;
        rx.recv().await.ok_or_else(|| "Vista cerrada".to_string())
    }
    #[cfg(not(target_os = "macos"))]
    {
        Ok(-1)
    }
}

pub fn send(
    analyzer: &mut VisualAnalyzer,
    handle: Option<&EngineHandle>,
    theme: &std::sync::Mutex<crate::preferences::Theme>,
) {
    let mut data = [0.; 96];
    let result = analyzer.poll(handle);
    if let Some(frame) = result.meters {
        data[95] = u8::from(frame.conserve) as f32;
        data[..3].copy_from_slice(&[frame.rms, frame.peak, result.pulse]);
        data[7..71].copy_from_slice(&frame.waveform);
    }
    let theme = theme.lock().unwrap();
    data[3..6].copy_from_slice(&theme.rgb());
    data[6] = match theme.style.as_str() {
        "pixel" => 1.,
        "gothic" => 2.,
        "y2k" => 3.,
        "minimal" => 4.,
        _ => 0.,
    };
    drop(theme);
    data[71..95].copy_from_slice(&result.spectrum);
    #[cfg(target_os = "macos")]
    // The mailbox copies this fixed payload synchronously on the visual worker.
    unsafe {
        curado_visual_audio(&data);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn view_allows_scroll_clipping_but_rejects_out_of_bounds_or_invalid_settings() {
        assert_eq!(std::mem::size_of::<View>(), 60);
        let mut v = View {
            rect: [0., -0.2, 0.8, 0.9],
            clip: [0.2, 0.],
            camera: [0.; 2],
            scene: 9,
            palette: 3,
            speed: 1.,
            glow: 1.,
            sensitivity: 1.,
            visible: 1,
            anchor: 4,
        };
        assert!(v.valid());
        v.anchor = 5;
        assert!(!v.valid());
        v.anchor = 0;
        v.clip[0] = 0.;
        assert!(!v.valid());
        v.rect[1] = 0.;
        assert!(v.valid());
        v.scene = 10;
        assert!(!v.valid());
        v.scene = 0;
        v.camera[0] = f32::NAN;
        assert!(!v.valid());
    }
}
