use super::Operation;

/// A tool that the panel gives AI, by its wire name: an MCP client calls it on the panel's server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Tool {
    /// `describe-resources`: the resources that the client reaches, and each one's fields, filters,
    /// sorts, search, writes and actions, with their JSON Schemas.
    DescribeResources,
    /// `list-records`: a page of a resource's records, searched, filtered and sorted as its list is.
    ListRecords,
    /// `get-record`: one record as its View page shows it, with its version token.
    GetRecord,
    /// `search-records`: the panel's global search across the resources.
    SearchRecords,
    /// `create-record`: a record, created through the resource's own create.
    CreateRecord,
    /// `update-record`: some fields of a record, saved through the resource's own update.
    UpdateRecord,
    /// `delete-record`: a record, deleted as the panel's delete action does, once the user confirms.
    DeleteRecord,
    /// `run-action`: an action on a record, on a selection of records, on a resource or on the panel,
    /// run as the panel runs it, once the user confirms one that can't be undone.
    RunAction,
}

impl Tool {
    /// Every tool, in the order that the server lists them.
    pub const ALL: [Self; 8] = [
        Self::DescribeResources,
        Self::ListRecords,
        Self::GetRecord,
        Self::SearchRecords,
        Self::CreateRecord,
        Self::UpdateRecord,
        Self::DeleteRecord,
        Self::RunAction,
    ];

    /// The tool's wire name, such as `list-records`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::DescribeResources => "describe-resources",
            Self::ListRecords => "list-records",
            Self::GetRecord => "get-record",
            Self::SearchRecords => "search-records",
            Self::CreateRecord => "create-record",
            Self::UpdateRecord => "update-record",
            Self::DeleteRecord => "delete-record",
            Self::RunAction => "run-action",
        }
    }

    /// The tool whose wire name is `name`.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tool| tool.name() == name)
    }

    pub(crate) const fn operation(self) -> Option<Operation<'static>> {
        Some(match self {
            Self::DescribeResources => Operation::Describe,
            Self::ListRecords => Operation::List,
            Self::GetRecord => Operation::Read,
            Self::SearchRecords => Operation::Search,
            Self::CreateRecord => Operation::Create,
            Self::UpdateRecord => Operation::Update,
            Self::DeleteRecord => Operation::Delete,
            Self::RunAction => return None,
        })
    }

    pub(crate) const fn writes(self) -> bool {
        matches!(
            self,
            Self::CreateRecord | Self::UpdateRecord | Self::DeleteRecord | Self::RunAction
        )
    }
}
