use std::collections::BTreeMap;

use halogen::form::{FileUpload, Hidden};
use halogen::i18n::Catalog;
use halogen::{Action, ActionDefinition, ActionResult, Input};
use laravel::auth::Access;
use laravel::db::Json;
use serde::{Deserialize, Serialize};

use crate::admin::newsroom::Newsroom;
use crate::admin::resources::MeetupResource;
use crate::models::{Meetup, MeetupPolicy, User};

/// The decks that the speakers send after the meetup, with the names they had on their computers.
#[derive(Input, Serialize, Deserialize)]
pub struct UploadSlidesInput {
    pub slides: Json<Vec<String>>,
    #[serde(default)]
    pub slide_names: Json<BTreeMap<String, String>>,
}

/// Adds the speakers' decks to a meetup once it's over, beside those it holds, without opening its
/// whole form: the decks keep their names, which the event page downloads them under.
#[derive(Action)]
pub struct UploadSlides;

impl Action<MeetupResource> for UploadSlides {
    type Input = UploadSlidesInput;

    fn definition(
        definition: ActionDefinition<Meetup, UploadSlidesInput>,
    ) -> ActionDefinition<Meetup, UploadSlidesInput> {
        definition.label(Newsroom::MeetupsUploadSlides).schema((
            FileUpload::new(UploadSlidesInput::slides)
                .disk("public")
                .directory("slides")
                .accepted_file_types(["application/pdf"])
                .max_size(20_480)
                .required()
                .max_files(8)
                .store_file_names_in(UploadSlidesInput::slide_names),
            Hidden::new(UploadSlidesInput::slide_names),
        ))
    }

    async fn authorize(user: &User, meetup: &Meetup) -> laravel::Result<Access> {
        Ok(MeetupPolicy::update(user, meetup))
    }

    async fn handle(meetup: &mut Meetup, _user: &User, input: UploadSlidesInput) -> laravel::Result<ActionResult> {
        let mut slides = meetup.slides.0.clone();
        slides.extend(input.slides.0);
        let mut names = meetup.slide_names.0.clone();
        names.extend(input.slide_names.0);
        meetup.update().slides(slides).slide_names(names).await?;
        Ok(ActionResult::success(Newsroom::MeetupsSlidesUploaded.message()))
    }
}
