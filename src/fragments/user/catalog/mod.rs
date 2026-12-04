mod list_item;
pub use list_item::ListItemUser;

use yew::{html, Component, ComponentLink, Html, Properties, ShouldRender};
use wasm_bindgen_futures::spawn_local;
use graphql_client::GraphQLQuery;
use log::debug;
use crate::error::Error;
use crate::fragments::buttons::ft_change_view_btn;
use crate::fragments::{ListState, list_errors::ListErrors, list_empty::ListEmpty};
use crate::fragments::switch_icon::res_loading_overlay;
use crate::services::resp_parsing;
use crate::types::{ShowUserShort, UsersQueryArg};
use crate::gqls::make_query;
use crate::gqls::user::{GetUsersShortList, get_users_short_list};

pub enum Msg {
    SwitchShowType,
    UpdateList(String),
    GetList,
    ResponseError(Error),
    ClearError,
}

#[derive(Properties, Clone)]
pub struct Props {
    pub arguments: Option<UsersQueryArg>,
}

pub struct CatalogUsers {
    error: Option<Error>,
    link: ComponentLink<Self>,
    props: Props,
    show_type: ListState,
    list: Vec<ShowUserShort>,
    loading: bool,
}

impl Component for CatalogUsers {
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
        let link = self.link.clone();
        if first_render {
            link.send_message(Msg::GetList);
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
                let ipt_users_arg = match &self.props.arguments {
                    Some(ref arg) => Some(get_users_short_list::IptUsersArg {
                        usersUuids: arg.users_uuids.clone(),
                        subscribers: arg.subscribers,
                        favorite: arg.favorite,
                        search: None,
                        excludeUuids: None,
                    }),
                    None => None,
                };
                spawn_local(async move {
                    let res = make_query(GetUsersShortList::build_query(get_users_short_list::Variables {
                        ipt_users_arg
                    })).await.unwrap();
                    debug!("users query: {}", res);
                    link.send_message(Msg::UpdateList(res));
                });
            },
            Msg::UpdateList(res) => {
                self.loading = false;
                match resp_parsing(res, "users") {
                    Ok(result) => self.list = result,
                    Err(err) => link.send_message(Msg::ResponseError(err)),
                }
                debug!("users list: {:?}", self.list);
            }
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
            <div id="users-box">
              <ListErrors error={self.error.clone()} clear_error={onclick_clear_error} />
              <div class="level" >
                <div class="level-left ">
                </div>
                <div class="level-right">
                  {ft_change_view_btn(onclick_change_view, &self.show_type)}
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

impl CatalogUsers {
    fn show_card(
        &self,
        show_comp: &ShowUserShort,
    ) -> Html {
        html!{
            <ListItemUser
                data={show_comp.clone()}
                show_list={self.show_type == ListState::List}
            />
        }
    }
}
