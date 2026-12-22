/// Builds a lightweight document_start JS snippet that injects cosmetic CSS hiding rules
/// produced by `adblock-rust` so ad placeholders and banners disappear cleanly on every page.
pub fn build_cosmetic_injection_js(selectors: &[String]) -> String {
    if selectors.is_empty() {
        return String::new();
    }
    let css = format!(
        "{} {{ display: none !important; visibility: hidden !important; }}",
        selectors.join(", ")
    );
    let escaped = serde_json::to_string(&css).unwrap_or_else(|_| "\"\"".to_string());
    format!(
        r#"(function() {{
  const css = {escaped};
  const apply = () => {{
    if (document.getElementById('fluxdl-shields-cosmetic')) return;
    const style = document.createElement('style');
    style.id = 'fluxdl-shields-cosmetic';
    style.textContent = css;
    (document.head || document.documentElement).appendChild(style);
  }};
  if (document.documentElement) apply();
  else document.addEventListener('DOMContentLoaded', apply, {{ once: true }});
}})();"#
    )
}
