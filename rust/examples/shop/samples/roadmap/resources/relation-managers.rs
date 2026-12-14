// The samples of docs/rust/resources/relation-managers.md, which no target compiles.

//#region resources/relation-managers/6
fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
    actions.add_with::<AttachAction>(|attach| attach.pick_from_table())
}
//#endregion resources/relation-managers/6
