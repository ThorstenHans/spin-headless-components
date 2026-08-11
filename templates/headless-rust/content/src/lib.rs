use crate::bindings::exports::thorstenhans::components::add::Guest;

mod bindings {
    wit_bindgen::generate!({
        path: "wit/world.wit",
    });
    use super::AdderComponent;
    export!(AdderComponent);
}

struct AdderComponent;

impl Guest for AdderComponent {
    #[allow(async_fn_in_trait)]
    fn add(a: u32, b: u32) -> u32 {
        a + b
    }
}
