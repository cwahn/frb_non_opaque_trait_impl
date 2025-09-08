pub trait SomeTrait {
    fn do_something(&self) -> String;
}

// #[flutter_rust_bridge::frb(non_opaque)]
pub struct SomeNonOpaqueStruct {
    pub value: String,
}

// Implementation

impl SomeTrait for SomeNonOpaqueStruct {
    fn do_something(&self) -> String {
        self.value.clone()
    }
}

#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
    // Default utilities - feel free to customize
    flutter_rust_bridge::setup_default_user_utils();
}
