mod app;
mod datetime;
mod editor;
mod preferences;
mod session;
mod shortcuts;
mod updater;
use crate::foundation::catalog;
#[test]
fn menu_snapshot() {
    catalog::init().unwrap();
    assert_eq!(catalog::menus().len(), 13);
    assert_eq!(catalog::menus().iter().flat_map(catalog::Menu::all).filter(|m| !m.id.is_empty()).count(), 480);
}
mod find;
mod instances;
mod interface;
mod printing;
mod workflows;
mod xml;
