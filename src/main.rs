#[cfg(not(target_os = "android"))]
fn main() {
    rustcraft::run_desktop();
}

#[cfg(target_os = "android")]
fn main() {}
