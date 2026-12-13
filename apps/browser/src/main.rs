use ore_browser_core::BrowserState;

fn main() {
    let mut browser = BrowserState::new();
    let first_tab = browser.create_tab();

    println!("ORE Browser development shell");
    println!("Created initial tab: {}", first_tab.get());
    println!("The native UI and Orion rendering adapter are not connected yet.");
}
