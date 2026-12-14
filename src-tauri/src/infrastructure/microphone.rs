use tauri::{App, Manager};

/// The Linux webview keeps the microphone off. The app only shows its own pages, so dictation may
/// use it; the user starts and stops each recording.
#[cfg(target_os = "linux")]
pub fn allow_dictation(app: &App) -> tauri::Result<()> {
    use webkit2gtk::{
        PermissionRequestExt, SettingsExt, UserMediaPermissionRequest,
        UserMediaPermissionRequestExt, WebViewExt, glib::object::Cast,
    };

    let Some(window) = app.get_webview_window("main") else {
        return Ok(());
    };
    window.with_webview(|webview| {
        let webview = webview.inner();
        if let Some(settings) = webview.settings() {
            settings.set_enable_media_stream(true);
        }
        webview.connect_permission_request(|_, request| {
            let Some(media) = request.downcast_ref::<UserMediaPermissionRequest>() else {
                return false;
            };
            if !media.is_for_audio_device() || media.is_for_video_device() {
                request.deny();
                return true;
            }
            request.allow();
            true
        });
    })
}

#[cfg(not(target_os = "linux"))]
pub fn allow_dictation(_: &App) -> tauri::Result<()> {
    Ok(())
}
