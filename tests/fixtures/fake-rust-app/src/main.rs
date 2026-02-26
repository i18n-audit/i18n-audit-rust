fn main() {
    let _ = t!("auth.failed");
    let _ = tr("messages.welcome");
    let _ = rust_i18n::t!("Reset Password");

    let section = "messages";
    let key = format!("{}.{}", section, "unused");
    let _ = t!(key);
}

fn t<T>(_value: T) -> String {
    String::new()
}

fn tr<T>(_value: T) -> String {
    String::new()
}