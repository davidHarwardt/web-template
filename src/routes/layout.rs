use maud::{html, Markup};



pub fn layout_raw(title: &str, inner: Markup) -> Markup {
    html! {
        (maud::DOCTYPE);
        html {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1.0";
                meta name="X-UA-Compatible" content="id=edge";

                title { (title) };
            };
            body {
                (inner);
            };
        }
    }
}


