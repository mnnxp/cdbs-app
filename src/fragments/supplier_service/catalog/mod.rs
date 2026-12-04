mod list_item;
pub use list_item::ListItemService;

use yew::{html, Component, ComponentLink, Html, ShouldRender, Properties};
use wasm_bindgen_futures::spawn_local;
use graphql_client::GraphQLQuery;
// use log::debug;

use crate::error::Error;
use crate::fragments::buttons::ft_change_view_btn;
use crate::fragments::{list_errors::ListErrors, list_empty::ListEmpty};
use crate::fragments::switch_icon::res_loading_overlay;
use crate::types::{ShowServiceShort, ServicesQueryArg};
use crate::services::resp_parsing;
use crate::gqls::make_query;
use crate::gqls::supplier_service::{GetServicesShortList, get_services_short_list};
use crate::fragments::ListState;

pub enum Msg {
    SwitchShowType,
    UpdateList(String),
    GetList,
    ResponseError(Error),
    ClearError,
}

pub struct CatalogServices {
    error: Option<Error>,
    link: ComponentLink<Self>,
    props: Props,
    show_type: ListState,
    list: Vec<ShowServiceShort>,
    loading: bool,
}

#[derive(Properties, Clone)]
pub struct Props {
    pub arguments: Option<ServicesQueryArg>,
}

impl Component for CatalogServices {
    type Message = Msg;
    type Properties = Props;

    fn create(props: Self::Properties, link: ComponentLink<Self>) -> Self {
        Self {
            error: None,
            link,
            props,
            show_type: ListState::get_from_storage(),
            list: Vec::new(),
            loading: true,
        }
    }

    fn rendered(&mut self, first_render: bool) {
        if first_render {
            self.link.send_message(Msg::GetList);
        }
    }

    fn update(&mut self, msg: Self::Message) -> ShouldRender {
        let link = self.link.clone();
        match msg {
            Msg::SwitchShowType => {
                match self.show_type {
                    ListState::Box => self.show_type = ListState::List,
                    _ => self.show_type = ListState::Box,
                }
                ListState::set_to_storage(&self.show_type);
            },
            Msg::GetList => {
                self.loading = true;
                let ipt_services_arg = self.props.arguments.as_ref().map(|arg| {
                    get_services_short_list::IptServicesArg {
                        servicesUuids: arg.services_uuids.clone(),
                        userUuid: arg.user_uuid.clone(),
                        companyUuid: arg.company_uuid.clone(),
                    }
                });
                spawn_local(async move {
                    let res = make_query(GetServicesShortList::build_query(get_services_short_list::Variables {
                        ipt_services_arg,
                        ipt_paginate: None,
                        images_only: Some(true)
                    })).await.unwrap();
                    link.send_message(Msg::UpdateList(res));
                });
            },
            Msg::UpdateList(res) => {
                self.loading = false;
                match resp_parsing::<Vec<ShowServiceShort>>(res, "services") {
                    Ok(result) => self.list = result,
                    Err(err) => link.send_message(Msg::ResponseError(err)),
                }
          },
          Msg::ResponseError(err) => self.error = Some(err),
          Msg::ClearError => self.error = None,
        }
        true
    }

    fn change(&mut self, props: Self::Properties) -> ShouldRender {
        if self.props.arguments == props.arguments {
            false
        } else {
            self.props = props;
            self.list.clear();
            self.error = None;
            self.link.send_message(Msg::GetList);
            true
        }
    }

    fn view(&self) -> Html {
        let onclick_clear_error = self.link.callback(|_| Msg::ClearError);
        let onclick_change_view = self.link.callback(|_|Msg::SwitchShowType);

        html!{
            <div id="services-box">
              <ListErrors error={self.error.clone()} clear_error={onclick_clear_error} />
              <div class="level" >
                <div class="level-left">
                </div>
                <div class="level-right">
                    <div class="buttons">
                        {ft_change_view_btn(onclick_change_view, &self.show_type)}
                    </div>
                </div>
              </div>
              <div class="has-overlay">
              {res_loading_overlay(self.loading)}
              {if self.list.is_empty() {
                html!{<ListEmpty />}
              } else { html!{
                <div class={self.show_type.get_container_class()}>
                  {for self.list.iter().map(|x| self.show_card(&x))}
                </div>
              }}}
              </div>
            </div>
        }
    }
}

impl CatalogServices {
    fn show_card(
        &self,
        show_service: &ShowServiceShort,
    ) -> Html {
        html!{
            <ListItemService
                data={show_service.clone()}
                show_list={self.show_type == ListState::List}
                />
        }
    }
}
