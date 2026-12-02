// Sem janela de console no executável final.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

const HOME: &str = "https://taketaketake.com/";
const DOMAIN: &str = "taketaketake.com";

// Bloqueia o menu de navegador do botão direito, mas mantém o de campos de texto
// e de texto selecionado (copiar/colar).
const INIT_SCRIPT: &str = r#"
document.addEventListener('contextmenu', (e) => {
  const t = e.target;
  const editable = t && t.closest && t.closest('input, textarea, [contenteditable=""], [contenteditable="true"]');
  const selected = String(window.getSelection() || '').length > 0;
  if (!editable && !selected) e.preventDefault();
});
"#;

/// Páginas que podem abrir dentro do app: o domínio do site e seus subdomínios.
fn is_allowed(url: &Url) -> bool {
    match url.scheme() {
        "https" | "http" => url
            .host_str()
            .map_or(false, |h| h == DOMAIN || h.ends_with(&format!(".{DOMAIN}"))),
        "about" | "data" | "blob" => true,
        _ => false,
    }
}

/// Links de outros sites abrem no navegador padrão.
fn open_external(handle: &AppHandle, url: &Url) {
    if matches!(url.scheme(), "http" | "https" | "mailto") {
        let _ = handle.opener().open_url(url.as_str(), None::<&str>);
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let nav_handle = app.handle().clone();
            let popup_handle = app.handle().clone();
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(HOME.parse()?))
                .title("TakeTakeTake")
                .inner_size(1280.0, 800.0)
                .min_inner_size(800.0, 600.0)
                .initialization_script(INIT_SCRIPT)
                .on_navigation(move |url| {
                    if is_allowed(url) {
                        return true;
                    }
                    open_external(&nav_handle, url);
                    false
                })
                // Links que tentam abrir janela nova (target=_blank, window.open):
                // do próprio site abrem na mesma janela; de fora, no navegador.
                .on_new_window(move |url, _features| {
                    if is_allowed(&url) {
                        if let Some(win) = popup_handle.get_webview_window("main") {
                            let _ = win.navigate(url);
                        }
                    } else {
                        open_external(&popup_handle, &url);
                    }
                    NewWindowResponse::Deny
                })
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o app");
}
