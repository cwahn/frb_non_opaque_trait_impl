pub trait SomeTrait {
    fn do_something(&self) -> String;
}

pub struct SomeNonOpaqueStruct {
    pub value: String,
}

#[flutter_rust_bridge::frb(opaque)]
pub struct SomeOpaqueStruct {
    pub value: String,
}

// Implementation

impl SomeTrait for SomeNonOpaqueStruct {
    fn do_something(&self) -> String {
        self.value.clone()
    }
}

impl SomeTrait for SomeOpaqueStruct {
    fn do_something(&self) -> String {
        self.value.clone()
    }
}

#[flutter_rust_bridge::frb(init)]
pub fn init_app() {
    // Default utilities - feel free to customize
    flutter_rust_bridge::setup_default_user_utils();
}
