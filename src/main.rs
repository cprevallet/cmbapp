extern crate gtk;
use gtk::prelude::*;
use gtk::{ Application, Builder, Window, Button};
use gtk::glib::clone;

fn build_ui(application: &gtk::Application) {
    let wintitle =  "HelloWorld";
    let builder = Builder::from_file("cmbtest.ui");
    let window: Window = builder.object("window1").expect("Couldn't get window");

    let b1: Button = builder.object("button1").expect("Couldn't get entry");
    let b2: Button = builder.object("button2").expect("Couldn't get entry");
    
    window.set_application(Some(application));
    window.set_title(Some(wintitle));

    b1.connect_clicked (clone!(#[strong] b2, move |_| {
        println!("button1 changed");
        println!("button2 = {:?}", b2.label());
        }
    ));

    window.present();
}
    


fn main() {
    let application = Application::new(
        Some("com.test.app"),
        Default::default(),
    );

    application.connect_activate(|app| {
        build_ui(app);
    });

    application.run();
}

