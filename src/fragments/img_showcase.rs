use std::collections::BTreeMap;
use yew::{classes, html, Component, ComponentLink, Html, Properties, ShouldRender, KeyboardEvent, MouseEvent, TouchEvent};
use wasm_bindgen_futures::spawn_local;
use log::debug;
use crate::services::{image_detector, LocaleKey};
use crate::types::{DownloadFile, UUID};

pub struct ImgShowcase {
    props: Props,
    selected_img: usize,
    show_image: bool,
    link: ComponentLink<Self>,
    img_arr: BTreeMap<usize, DownloadFile>,
    touch_x: Option<f64>,
}

#[derive(Properties, Clone)]
pub struct Props {
    pub object_uuid: UUID,
    pub file_arr: Vec<DownloadFile>,
}

#[derive(Clone)]
pub enum Msg {
    ParsingFiles,
    SetImgArr(BTreeMap<usize, DownloadFile>),
    SetSelectImg(usize),
    Slide(i32),
    Key(String),
    TouchStart(f64),
    TouchEnd(f64),
    ShowImg,
    Ignore,
}

impl Component for ImgShowcase {
    type Message = Msg;
    type Properties = Props;

    fn create(props: Self::Properties, link: ComponentLink<Self>) -> Self {
        ImgShowcase {
            props,
            selected_img: 0,
            link,
            show_image: false,
            img_arr: BTreeMap::new(),
            touch_x: None,
        }
    }

    fn rendered(&mut self, first_render: bool) {
        if first_render {
            self.link.send_message(Msg::ParsingFiles);
        }
    }

    fn update(&mut self, msg: Self::Message) -> ShouldRender {
        let link = self.link.clone();

        match msg {
            Msg::ParsingFiles => {
                let file_arr = self.props.file_arr.clone();
                spawn_local(async move {
                    let mut img_arr: BTreeMap<usize, DownloadFile> = BTreeMap::new();
                    let mut key = 0;

                    for file_data in &file_arr {
                        if image_detector(&file_data.filename) {
                            img_arr.insert(key, file_data.clone());
                            key += 1;
                        }
                    }

                    link.send_message(Msg::SetImgArr(img_arr));
                });
            },
            Msg::SetImgArr(img_arr) => {
                self.selected_img = self.selected_img.min(img_arr.len().saturating_sub(1));
                self.img_arr = img_arr;
            },
            Msg::SetSelectImg(index) => self.selected_img = index,
            Msg::Slide(step) => {
                let total = self.img_arr.len() as i32;
                if total > 1 {
                    self.selected_img = (self.selected_img as i32 + step).rem_euclid(total) as usize;
                }
            },
            Msg::Key(key) => match key.as_str() {
                "ArrowLeft" => link.send_message(Msg::Slide(-1)),
                "ArrowRight" => link.send_message(Msg::Slide(1)),
                "Escape" => self.show_image = false,
                _ => (),
            },
            Msg::TouchStart(x) => self.touch_x = Some(x),
            Msg::TouchEnd(x) => {
                if let Some(start) = self.touch_x.take() {
                    let dx = x - start;
                    if dx.abs() > 40.0 {
                        if dx < 0.0 {
                            link.send_message(Msg::Slide(1));
                        } else {
                            link.send_message(Msg::Slide(-1));
                        }
                    }
                }
            },
            Msg::ShowImg => self.show_image = !self.show_image,
            Msg::Ignore => {}
        };
        true
    }

    fn change(&mut self, props: Self::Properties) -> ShouldRender {
        if self.props.object_uuid == props.object_uuid &&
              self.props.file_arr.len() == props.file_arr.len() {
            debug!("no change: {:?}", self.props.file_arr.len());
            false
        } else {
            self.props = props;
            self.selected_img = 0;
            self.show_image = false;
            self.link.send_message(Msg::ParsingFiles);
            debug!("change: {:?}", self.props.file_arr.len());
            true
        }
    }

    fn view(&self) -> Html {
        if self.img_arr.is_empty() {
            return html!{<div class="pl-3" />};
        }
        let total = self.img_arr.len();
        let onclick_show_image = self.link.callback(|_| Msg::ShowImg);
        let onkeydown = self.link.callback(|e: KeyboardEvent| Msg::Key(e.key()));
        let ontouchstart = self.link.callback(|e: TouchEvent| {
            Msg::TouchStart(e.changed_touches().get(0).map(|t| t.client_x() as f64).unwrap_or_default())
        });
        let ontouchend = self.link.callback(|e: TouchEvent| {
            Msg::TouchEnd(e.changed_touches().get(0).map(|t| t.client_x() as f64).unwrap_or_default())
        });
        html!{
            <div class="column is-one-quarter show-img-box m-0">
                <div class="showImg img-slider" tabindex="0"
                    onkeydown={onkeydown}
                    ontouchstart={ontouchstart}
                    ontouchend={ontouchend}>
                    <div class="outBox">
                        <div class="itemBox">
                            {for self.img_arr.iter().map(|x| self.item_generator(x))}
                        </div>
                    </div>
                    <div class="mainImgBox">
                        {match self.img_arr.get(&self.selected_img) {
                            Some(img_data) => html!{
                                <img key={img_data.uuid.clone()}
                                    class="slide-img"
                                    onclick={onclick_show_image}
                                    src={img_data.download_url.clone()} alt="" />
                            },
                            None => html!{},
                        }}
                    </div>
                    {self.modal_full_image(total)}
                </div>
            </div>
        }
    }
}

impl ImgShowcase {
    fn item_generator(
        &self,
        img_item: (&usize, &DownloadFile)
    ) -> Html {
        let (idx, img_data) = img_item;
        let saved_idx = *idx;
        let onclick_select_img = self.link.callback(move |_| Msg::SetSelectImg(saved_idx));

        let mut classes_img = classes!("item");
        if self.selected_img == saved_idx {
            classes_img.push("active")
        };

        html!(
            <div key={img_data.uuid.clone()} class={classes_img} onclick={onclick_select_img}>
                <img src={img_data.download_url.clone()} loading="lazy" alt={img_data.filename.clone()} />
            </div>
        )
    }

    fn slider_nav(&self, total: usize) -> Html {
        if total < 2 {
            return html!{}
        }
        let prev = self.link.callback(|e: MouseEvent| { e.stop_propagation(); Msg::Slide(-1) });
        let next = self.link.callback(|e: MouseEvent| { e.stop_propagation(); Msg::Slide(1) });
        html!{<>
            <button class="button is-ghost slide-nav is-prev" onclick={prev} aria-label={LocaleKey::PreviousImage.get_value()}>
                <span class="icon is-small"><i class="fas fa-chevron-left"></i></span>
            </button>
            <button class="button is-ghost slide-nav is-next" onclick={next} aria-label={LocaleKey::NextImage.get_value()}>
                <span class="icon is-small"><i class="fas fa-chevron-right"></i></span>
            </button>
            <span class="slide-counter">{format!("{}/{}", self.selected_img + 1, total)}</span>
        </>}
    }

    fn modal_full_image(&self, total: usize) -> Html {
        let onclick_show_image = self.link.callback(|_| Msg::ShowImg);
        let class_modal = match &self.show_image {
            true => "modal is-active",
            false => "modal",
        };

        match self.img_arr.get(&self.selected_img) {
            Some(img_data) => html! {
                <div class={class_modal}>
                    <div class="modal-background" onclick={onclick_show_image.clone()} />
                    <div class="modal-content img-slider-modal">
                        <p class="image">
                            <img key={img_data.uuid.clone()} class="slide-img"
                                src={img_data.download_url.clone()} loading="lazy"
                                alt={img_data.filename.clone()} />
                        </p>
                        {self.slider_nav(total)}
                    </div>
                    <button class="modal-close is-large" aria-label={LocaleKey::Close.get_value()} onclick={onclick_show_image} />
                </div>
            },
            None => html!{},
        }
    }
}
