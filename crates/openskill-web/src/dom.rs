use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    Blob, BlobPropertyBag, Document, Element, HtmlAnchorElement, HtmlElement, HtmlInputElement,
    HtmlSelectElement, HtmlTextAreaElement, Storage, Url, UrlSearchParams, Window,
};

pub fn window() -> Option<Window> {
    web_sys::window()
}

pub fn document() -> Option<Document> {
    window()?.document()
}

pub fn by_id(id: &str) -> Option<Element> {
    document()?.get_element_by_id(id)
}

pub fn set_html(id: &str, html: &str) {
    if let Some(el) = by_id(id) {
        el.set_inner_html(html);
    }
}

pub fn set_text(id: &str, text: &str) {
    if let Some(el) = by_id(id) {
        el.set_text_content(Some(text));
    }
}

pub fn set_hidden(id: &str, hidden: bool) {
    if let Some(el) = by_id(id) {
        let cl = el.class_list();
        if hidden {
            let _ = cl.add_1("hidden");
        } else {
            let _ = cl.remove_1("hidden");
        }
    }
}

pub fn toggle_class(id: &str, cls: &str, active: bool) {
    if let Some(el) = by_id(id) {
        let cl = el.class_list();
        if active {
            let _ = cl.add_1(cls);
        } else {
            let _ = cl.remove_1(cls);
        }
    }
}

pub fn input_value(id: &str) -> String {
    by_id(id)
        .and_then(|el| el.dyn_into::<HtmlInputElement>().ok())
        .map(|i| i.value())
        .unwrap_or_default()
}

pub fn set_input_value(id: &str, val: &str) {
    if let Some(inp) = by_id(id).and_then(|el| el.dyn_into::<HtmlInputElement>().ok()) {
        inp.set_value(val);
    }
}

pub fn select_value(id: &str) -> String {
    by_id(id)
        .and_then(|el| el.dyn_into::<HtmlSelectElement>().ok())
        .map(|s| s.value())
        .unwrap_or_default()
}

pub fn set_select_value(id: &str, val: &str) {
    if let Some(sel) = by_id(id).and_then(|el| el.dyn_into::<HtmlSelectElement>().ok()) {
        sel.set_value(val);
    }
}

pub fn focus_id(id: &str) {
    if let Some(el) = by_id(id).and_then(|e| e.dyn_into::<HtmlElement>().ok()) {
        let _ = el.focus();
    }
}

pub fn local_storage() -> Option<Storage> {
    window()?.local_storage().ok().flatten()
}

pub fn storage_get(key: &str) -> Option<String> {
    local_storage()?.get_item(key).ok().flatten()
}

pub fn storage_set(key: &str, value: &str) {
    if let Some(s) = local_storage() {
        let _ = s.set_item(key, value);
    }
}

pub fn storage_remove(key: &str) {
    if let Some(s) = local_storage() {
        let _ = s.remove_item(key);
    }
}

pub fn query_param(name: &str) -> Option<String> {
    let search = window()?.location().search().ok()?;
    let params = UrlSearchParams::new_with_str(&search).ok()?;
    params.get(name).filter(|v| !v.trim().is_empty())
}

pub fn esc(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn safe_url(url: &str) -> String {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Ok(parsed) = Url::new(trimmed) {
        let proto = parsed.protocol();
        if proto == "https:" || proto == "http:" {
            return parsed.href();
        }
    }
    String::new()
}

pub fn format_int(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (idx, ch) in s.chars().rev().enumerate() {
        if idx > 0 && idx % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out.chars().rev().collect()
}

pub fn format_compact(n: u64) -> String {
    if n >= 1_000_000 {
        let v = (n as f64) / 1_000_000.0;
        let s = format!("{v:.1}");
        format!("{}M", s.trim_end_matches(".0"))
    } else if n >= 1_000 {
        let v = (n as f64) / 1_000.0;
        let s = format!("{v:.1}");
        format!("{}k", s.trim_end_matches(".0"))
    } else {
        n.to_string()
    }
}

pub fn format_rank(rank: u32) -> String {
    if rank == 0 {
        "LIVE".to_string()
    } else {
        format!("#{rank:02}")
    }
}

pub fn format_score(score: f64) -> String {
    format!("{score:.1}")
}

pub fn format_date_short(iso: &str) -> String {
    if iso.len() >= 10 {
        iso[..10].to_string()
    } else if iso.is_empty() {
        "-".to_string()
    } else {
        iso.to_string()
    }
}

pub fn format_days_ago(days: u64) -> String {
    if days == 0 {
        "today".to_string()
    } else if days < 30 {
        format!("{days}d ago")
    } else if days < 365 {
        format!("{}mo ago", days / 30)
    } else {
        format!("{}y ago", days / 365)
    }
}

pub async fn copy_to_clipboard(text: &str) -> bool {
    if text.is_empty() {
        return false;
    }
    if let Some(win) = window() {
        let clipboard = win.navigator().clipboard();
        let promise = clipboard.write_text(text);
        if JsFuture::from(promise).await.is_ok() {
            return true;
        }
    }
    // Fallback textarea copy for non-secure contexts
    let Some(doc) = document() else {
        return false;
    };
    let Some(body) = doc.body() else {
        return false;
    };
    let Ok(el) = doc.create_element("textarea") else {
        return false;
    };
    let Ok(ta) = el.dyn_into::<HtmlTextAreaElement>() else {
        return false;
    };
    ta.set_value(text);
    let _ = ta.set_attribute("readonly", "");
    let _ = ta.set_attribute("style", "position:fixed;top:-9999px;left:-9999px;");
    let _ = body.append_child(&ta);
    ta.select();
    // Try execCommand via Reflect if available
    let copied = js_sys::Reflect::get(&doc, &"execCommand".into())
        .ok()
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok())
        .and_then(|f| f.call1(&doc, &"copy".into()).ok())
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let _ = body.remove_child(&ta);
    copied
}

pub fn download_text_file(filename: &str, content: &str) {
    let Some(doc) = document() else { return };
    let Some(body) = doc.body() else { return };
    let parts = js_sys::Array::new();
    parts.push(&wasm_bindgen::JsValue::from_str(content));
    let bag = BlobPropertyBag::new();
    bag.set_type("text/plain;charset=utf-8");
    let Ok(blob) = Blob::new_with_str_sequence_and_options(&parts, &bag) else {
        return;
    };
    let Ok(url) = Url::create_object_url_with_blob(&blob) else {
        return;
    };
    if let Some(a) = doc
        .create_element("a")
        .ok()
        .and_then(|e| e.dyn_into::<HtmlAnchorElement>().ok())
    {
        a.set_href(&url);
        a.set_download(filename);
        let _ = body.append_child(&a);
        a.click();
        let _ = body.remove_child(&a);
    }
    let _ = Url::revoke_object_url(&url);
}

pub fn open_browser_url(url: &str) {
    let safe = safe_url(url);
    if safe.is_empty() {
        return;
    }
    if let Some(win) = window() {
        let _ = win.open_with_url_and_target_and_features(&safe, "_blank", "noopener,noreferrer");
    }
}
