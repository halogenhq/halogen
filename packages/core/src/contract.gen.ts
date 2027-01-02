/**
 * Where a queued run is.
 *
 * This interface was referenced by `HalogenContractV1HTTPAPI`'s JSON-Schema
 * via the `definition` "RunState".
 */
export type RunState = 'queued' | 'finished' | 'cancelled';

/**
 * The success bodies of the panel's HTTP API. Its errors are the `Problem` of the errors file, a record is the resource's own JSON, and a search answers a list of `GlobalSearchResultGroup`.
 */
export interface HalogenContractV1HTTPAPI {
    [k: string]: unknown;
}
/**
 * The body of the `202` to an action that the queue runs, whose `Location` header holds the same URL.
 *
 * This interface was referenced by `HalogenContractV1HTTPAPI`'s JSON-Schema
 * via the `definition` "AcceptedRun".
 */
export interface AcceptedRun {
    /**
     * The URL of the run, which answers its `RunStatus`.
     */
    run: string;
}
/**
 * What an action of a resource did, or the detach of related records. `data` is the data that the action answers with, or `null` without any.
 *
 * This interface was referenced by `HalogenContractV1HTTPAPI`'s JSON-Schema
 * via the `definition` "ActionRunResult".
 */
export interface ActionRunResult {
    data: unknown;
    /**
     * The outcome of each record that the request selected, or none for an action of the resource as a whole.
     */
    records: RecordOutcome[];
}
/**
 * What an action of the panel did, which runs on no resource: the data that it answers with, or `null` without any.
 *
 * This interface was referenced by `HalogenContractV1HTTPAPI`'s JSON-Schema
 * via the `definition` "PanelActionResult".
 */
export interface PanelActionResult {
    data: unknown;
}
/**
 * A page of a resource's records: Laravel's paginator, beside the page's groups and the summaries. The list's pagination decides the rest of its keys. Numbered pages carry `current_page`, `from` and `to`, with `total`, `last_page` and `links` when the list counts its records, and cursor pages `next_cursor` and `prev_cursor`.
 *
 * This interface was referenced by `HalogenContractV1HTTPAPI`'s JSON-Schema
 * via the `definition` "RecordPage".
 */
export interface RecordPage {
    current_page?: number;
    current_page_url?: string;
    /**
     * The page's records, each as the resource represents it.
     */
    data: ResourceRecord[];
    first_page_url?: string;
    /**
     * The position of the page's first record, `null` on an empty page.
     */
    from?: number | null;
    /**
     * The groups of the page's records, on a page that the request groups.
     */
    groups?: RecordGroup[];
    last_page?: number;
    last_page_url?: string;
    links?: PaginatorLink[];
    next_cursor?: string | null;
    next_page_url: string | null;
    path?: string;
    per_page: number;
    prev_cursor?: string | null;
    prev_page_url: string | null;
    /**
     * The summaries of the columns, when the request asks for them and the list sums any up.
     */
    summaries?: TableSummaries;
    /**
     * The position of the page's last record, `null` on an empty page.
     */
    to?: number | null;
    total?: number;
}
/**
 * A queued run, which the URL of its `202` answers to the user who started it.
 *
 * This interface was referenced by `HalogenContractV1HTTPAPI`'s JSON-Schema
 * via the `definition` "RunStatus".
 */
export interface RunStatus {
    /**
     * The action's name.
     */
    action: string;
    /**
     * The run's ID.
     */
    id: string;
    /**
     * How much of the run is done, in percent.
     */
    progress: number;
    /**
     * The outcome of each record, once the run ended.
     */
    records?: RecordOutcome[];
    /**
     * Where the run is.
     */
    status: RunState;
}
/**
 * A part of a message, told apart by its `type`.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ConversationPart".
 */
export type ConversationPart = TextMessagePart | StepStartMessagePart | ToolMessagePart;
/**
 * An event of a run's stream, the JSON of a server-sent `data:` line, in the AI SDK's UI message stream protocol, version 1.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "MessageChunk".
 */
export type MessageChunk =
    | StartChunk
    | StartStepChunk
    | TextStartChunk
    | TextDeltaChunk
    | TextEndChunk
    | ToolInputAvailableChunk
    | ToolApprovalRequestChunk
    | ToolApprovalResponseChunk
    | ToolOutputAvailableChunk
    | ToolOutputErrorChunk
    | ToolOutputDeniedChunk
    | MessageMetadataChunk
    | FinishStepChunk
    | WaitChunk
    | ErrorChunk
    | AbortChunk
    | FinishChunk;
/**
 * The writer of a message.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "MessageRole".
 */
export type MessageRole = 'user' | 'assistant';
/**
 * The state of an answer's run.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "MessageStatus".
 */
export type MessageStatus = 'running' | 'awaitingApproval' | 'completed' | 'stopped' | 'failed' | 'interrupted';
/**
 * What a message shares, by reference. The server reads each again as the user.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "SharedContext".
 */
export type SharedContext = SharedRecord | SharedList | SharedSelection | SharedForm | SharedScreen;
/**
 * Whether more of a text may come.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "TextState".
 */
export type TextState = 'streaming' | 'done';
/**
 * The state of a call of a tool.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ToolCallState".
 */
export type ToolCallState =
    | 'input-available'
    | 'approval-requested'
    | 'approval-responded'
    | 'output-available'
    | 'output-error'
    | 'output-denied';
/**
 * What the user reads of a tool's result, by the tool: a screen for `show-screen`, suggestions for `suggest-edits`, and a summary for any other.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ToolOutput".
 */
export type ToolOutput = ToolSummary | ScreenOutput | EditSuggestions;

/**
 * The panel's assistant: a user's conversations, the requests that go on with them, and the events of a run's stream, in the AI SDK's UI message stream protocol.
 */
export interface HalogenContractV1Assistant {
    [k: string]: unknown;
}
/**
 * The user's stop of the run.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "AbortChunk".
 */
export interface AbortChunk {
    /**
     * Why it stopped.
     */
    reason?: string;
    type: 'abort';
}
/**
 * The user's answer to a proposal.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ApprovalAnswer".
 */
export interface ApprovalAnswer {
    /**
     * Whether it may run.
     */
    approved: boolean;
    /**
     * The proposal's ID.
     */
    id: string;
    /**
     * What the model should know of a refusal.
     */
    reason?: string;
}
/**
 * The JSON body that answers the proposals of a message, `POST {conversation}/approvals`. It names each one that waits, and answers with the stream.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ApprovalsWrite".
 */
export interface ApprovalsWrite {
    /**
     * An answer to each proposal.
     *
     * @minItems 1
     */
    answers: [ApprovalAnswer, ...ApprovalAnswer[]];
}
/**
 * The panel's assistant, as every page of a user who may open it shares it.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "AssistantPanel".
 */
export interface AssistantPanel {
    /**
     * Whether the user may share a screen with the team and pin it for them.
     */
    canShareScreens?: boolean;
    /**
     * Where the user's conversations answer, `{panel}/assistant/conversations`, which the URL of each, of its messages and of its run extend.
     */
    conversationsUrl: string;
    /**
     * The text under the heading of an empty conversation.
     */
    description?: string;
    /**
     * The keyboard shortcuts that open the assistant, in one string, each apart by a space, as UI SDK takes them: `mod+j`.
     */
    keyBindings?: string;
    /**
     * The page that lists the saved screens, in a panel that keeps them.
     */
    screensUrl?: string;
    /**
     * The questions to start with, as the user would ask them.
     *
     * @maxItems 4
     */
    suggestions?: [] | [string] | [string, string] | [string, string, string] | [string, string, string, string];
}
/**
 * A conversation of the user, in one panel and tenant.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "Conversation".
 */
export interface Conversation {
    /**
     * Its ID, a ULID.
     */
    id: string;
    /**
     * When its last message was written, in RFC 3339.
     */
    lastMessageAt: string;
    /**
     * The run of its last answer, when it is `running` or `awaitingApproval`.
     */
    status?: MessageStatus;
    /**
     * The first message's words until the user renames it.
     */
    title: string;
}
/**
 * A message of a conversation, a `UIMessage` of the AI SDK.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ConversationMessage".
 */
export interface ConversationMessage {
    /**
     * Its ID, a ULID.
     */
    id: string;
    /**
     * What the panel says of the message beside its parts.
     */
    metadata: ConversationMessageMetadata;
    /**
     * What it holds, in order.
     */
    parts: ConversationPart[];
    /**
     * Who wrote it.
     */
    role: MessageRole;
}
/**
 * What the panel says of a message beside its parts.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ConversationMessageMetadata".
 */
export interface ConversationMessageMetadata {
    /**
     * The conversation that the message belongs to, which a first message has just opened.
     */
    conversationId: string;
    /**
     * When it was written, in RFC 3339.
     */
    createdAt: string;
    /**
     * What the user shared with the message, as its chips name it.
     */
    shared?: SharedContextLabel[];
    /**
     * Where the run of an answer is. The user's own message has none.
     */
    status?: MessageStatus;
}
/**
 * What a message shared, as the conversation shows it.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "SharedContextLabel".
 */
export interface SharedContextLabel {
    /**
     * Its words, such as a record's title.
     */
    label: string;
    /**
     * Where it leads, while it has a page that the user may open.
     */
    url?: string;
}
/**
 * A text of a message: the user's as they typed it, the assistant's as Markdown.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "TextMessagePart".
 */
export interface TextMessagePart {
    /**
     * Whether more of it may come.
     */
    state?: TextState;
    /**
     * The text.
     */
    text: string;
    type: 'text';
}
/**
 * The start of a step of the run, one call of the model.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "StepStartMessagePart".
 */
export interface StepStartMessagePart {
    type: 'step-start';
}
/**
 * A call of a tool, as the AI SDK's `dynamic-tool` part. `output`, `errorText` and `approval` follow its `state`.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ToolMessagePart".
 */
export interface ToolMessagePart {
    /**
     * The proposal that the call waits or waited for.
     */
    approval?: ToolApproval;
    /**
     * Why the call did nothing.
     */
    errorText?: string;
    /**
     * The arguments that the model sent.
     */
    input: {};
    /**
     * What the user reads of the call's result. What the model read is `GET {conversation}/calls/{call}`.
     */
    output?: ToolOutput;
    /**
     * Where the call is.
     */
    state: ToolCallState;
    /**
     * What the call does, in the user's words.
     */
    title?: string;
    /**
     * The call's ID in the conversation.
     */
    toolCallId: string;
    /**
     * The tool's wire name, such as `list-records`.
     */
    toolName: string;
    type: 'dynamic-tool';
}
/**
 * A proposal and the user's answer to it.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ToolApproval".
 */
export interface ToolApproval {
    /**
     * What the user answered. Absent while the call waits.
     */
    approved?: boolean;
    /**
     * What the user is asked to approve.
     */
    descriptor?: Proposal;
    /**
     * The ID that an approval names, a ULID.
     */
    id: string;
    /**
     * What the user said as they declined.
     */
    reason?: string;
}
/**
 * A write that the assistant asks to make, in the panel's own words. Its records and values are frozen on the server.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "Proposal".
 */
export interface Proposal {
    /**
     * The fields that a save changes, with the value that each has and the one that it takes.
     */
    changes?: ActivityChange[];
    /**
     * How many records it writes, when there are more than `records` names.
     */
    count?: number;
    /**
     * Whether it destroys or unlinks what it writes, as a delete does.
     */
    destructive?: boolean;
    /**
     * When it lapses, in RFC 3339.
     */
    expiresAt: string;
    /**
     * The drawings of the icons that the fields of `changes` and `input` name. Absent without one.
     */
    iconNodes?: IconNodes;
    /**
     * The values that an action runs with, in its modal's order, under its fields' labels. Absent for another write, and for an action without a modal.
     */
    input?: ProposalInput[];
    /**
     * What it does, such as `Publish`.
     */
    label: string;
    /**
     * The records that it writes, up to ten of them by title.
     */
    records: ProposalRecord[];
    /**
     * What it writes in one line, such as `Approve 10 comments`, `Save “Rust 1.92 in practice”` or `Create post`, which heads its card and stays in the conversation once the user answers.
     */
    summary: string;
    /**
     * Whether the user can put back what it writes: by the Undo that its step offers, as an undoable action's, or from the trash that a delete moves the records to, when the policy lets them restore each. Absent for a create and a save.
     */
    undoable?: boolean;
}
/**
 * A value that an action runs with, as the model wrote it.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ProposalInput".
 */
export interface ProposalInput {
    /**
     * The modal's field, which formats the value as the modal would.
     */
    component?: Component;
    /**
     * The field's name.
     */
    field: string;
    /**
     * The field's label.
     */
    label: string;
    /**
     * The value.
     */
    value: unknown;
}
/**
 * A record that a proposal writes.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ProposalRecord".
 */
export interface ProposalRecord {
    /**
     * The first line of what the list's card shows under its title, such as a comment's first line, when the user sees that column.
     */
    description?: string;
    /**
     * Its title.
     */
    title: string;
    /**
     * Its page, when it has one that the user may open.
     */
    url?: string;
}
/**
 * A line on what a call did or read, with links to its records.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ToolSummary".
 */
export interface ToolSummary {
    /**
     * The toast of the action that ran, which offers its Undo.
     */
    notification?: Notification;
    /**
     * The records that it read or wrote, up to ten.
     */
    records?: ProposalRecord[];
    /**
     * The line, such as `Read 12 posts`.
     */
    summary: string;
    /**
     * Which of the toast's actions undoes the run, and until when. A stored message has neither once the run was undone or the time passed.
     */
    undo?: ToolUndo;
    /**
     * What the user's undo of the run did, in a stored message. A stream leaves it out.
     */
    undone?: UndoneRun;
}
/**
 * The undo that a run offers.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ToolUndo".
 */
export interface ToolUndo {
    /**
     * The name of the action among the toast's.
     */
    action: string;
    /**
     * When the undo ends, in RFC 3339. A client stops offering it then.
     */
    expiresAt: string;
}
/**
 * What an undo did with the records of a run.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "UndoneRun".
 */
export interface UndoneRun {
    /**
     * The records that changed since the run, which keep their values.
     */
    kept: number;
    /**
     * The records that are gone, or that the user may no longer change.
     */
    refused: number;
    /**
     * The records that it put back.
     */
    restored: number;
}
/**
 * The screen that the assistant composed.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ScreenOutput".
 */
export interface ScreenOutput {
    /**
     * The screen. Each part's data loads from its own URL.
     */
    screen: ScreenView;
}
/**
 * The values that the assistant suggests for the form that the user shared, which a form of the same record takes while it shows.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "EditSuggestions".
 */
export interface EditSuggestions {
    /**
     * The record's route key. Absent for a form that creates one.
     */
    key?: RecordKey;
    /**
     * The form's resource's slug.
     */
    resource: string;
    /**
     * A value for each field.
     */
    suggestions: EditSuggestion[];
}
/**
 * A value suggested for a field, checked as the form's input.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "EditSuggestion".
 */
export interface EditSuggestion {
    /**
     * The field's name, or the path of an item's field, as `chapters.2.title`.
     */
    field: string;
    /**
     * The field's label.
     */
    label: string;
    /**
     * The value.
     */
    value: unknown;
}
/**
 * The JSON body of a message, `POST {panel}/assistant/conversations`, which opens a conversation, or `POST {conversation}/messages`. It answers with the stream.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ConversationMessageWrite".
 */
export interface ConversationMessageWrite {
    /**
     * What the user shares with it.
     *
     * @maxItems 10
     */
    context?:
        | []
        | [SharedContext]
        | [SharedContext, SharedContext]
        | [SharedContext, SharedContext, SharedContext]
        | [SharedContext, SharedContext, SharedContext, SharedContext]
        | [SharedContext, SharedContext, SharedContext, SharedContext, SharedContext]
        | [SharedContext, SharedContext, SharedContext, SharedContext, SharedContext, SharedContext]
        | [SharedContext, SharedContext, SharedContext, SharedContext, SharedContext, SharedContext, SharedContext]
        | [
              SharedContext,
              SharedContext,
              SharedContext,
              SharedContext,
              SharedContext,
              SharedContext,
              SharedContext,
              SharedContext
          ]
        | [
              SharedContext,
              SharedContext,
              SharedContext,
              SharedContext,
              SharedContext,
              SharedContext,
              SharedContext,
              SharedContext,
              SharedContext
          ]
        | [
              SharedContext,
              SharedContext,
              SharedContext,
              SharedContext,
              SharedContext,
              SharedContext,
              SharedContext,
              SharedContext,
              SharedContext,
              SharedContext
          ];
    /**
     * The message, which isn't blank. The server drops the spaces at its ends first.
     */
    text: string;
}
/**
 * A record's page.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "SharedRecord".
 */
export interface SharedRecord {
    /**
     * The record's route key.
     */
    key: RecordKey;
    /**
     * The key of the parent's record, for a nested resource.
     */
    parent?: RecordKey;
    /**
     * The resource's slug.
     */
    resource: string;
    type: 'record';
}
/**
 * A list as it is filtered, searched and sorted.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "SharedList".
 */
export interface SharedList {
    /**
     * The key of the parent's record, for a nested resource.
     */
    parent?: RecordKey;
    /**
     * The list's query string, without its `?`.
     */
    query: string;
    /**
     * The resource's slug.
     */
    resource: string;
    type: 'list';
}
/**
 * The records selected in a list.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "SharedSelection".
 */
export interface SharedSelection {
    /**
     * The key of the parent's record, for a nested resource.
     */
    parent?: RecordKey;
    /**
     * The list's query string, without its `?`, which a selection of every record matches.
     */
    query?: string;
    /**
     * The resource's slug.
     */
    resource: string;
    /**
     * The selection, as a bulk action sends it.
     */
    selection: BulkSelection;
    type: 'selection';
}
/**
 * The form that the user is editing. Its values travel, since only the browser has them.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "SharedForm".
 */
export interface SharedForm {
    /**
     * The record's route key. Absent for a form that creates one.
     */
    key?: RecordKey;
    /**
     * The key of the parent's record, for a nested resource.
     */
    parent?: RecordKey;
    /**
     * The resource's slug.
     */
    resource: string;
    type: 'form';
    /**
     * The fields' values by name, but secrets and files.
     */
    values: {};
}
/**
 * A saved screen.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "SharedScreen".
 */
export interface SharedScreen {
    /**
     * The screen's ID.
     */
    id: string;
    type: 'screen';
}
/**
 * A conversation with its messages, `GET {panel}/assistant/conversations/{id}`.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ConversationMessages".
 */
export interface ConversationMessages {
    /**
     * The conversation.
     */
    conversation: Conversation;
    /**
     * Its messages, oldest first.
     */
    messages: ConversationMessage[];
}
/**
 * A page of the user's conversations, the last one used first, `GET {panel}/assistant/conversations`.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ConversationPage".
 */
export interface ConversationPage {
    /**
     * The page's conversations.
     */
    data: Conversation[];
    /**
     * What the query's `cursor` takes for the page after this one. Absent on the last.
     */
    nextCursor?: string;
}
/**
 * The JSON body that renames a conversation, `PATCH {conversation}`.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ConversationWrite".
 */
export interface ConversationWrite {
    /**
     * Its title.
     */
    title: string;
}
/**
 * A failure of the run. `finish` follows.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ErrorChunk".
 */
export interface ErrorChunk {
    /**
     * What the user reads.
     */
    errorText: string;
    type: 'error';
}
/**
 * The end of the message. `data: [DONE]` follows.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "FinishChunk".
 */
export interface FinishChunk {
    /**
     * What the panel says of the answer.
     */
    messageMetadata: ConversationMessageMetadata;
    type: 'finish';
}
/**
 * The end of a step.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "FinishStepChunk".
 */
export interface FinishStepChunk {
    type: 'finish-step';
}
/**
 * The start of a message, which a reader that follows a run gets first too.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "StartChunk".
 */
export interface StartChunk {
    /**
     * The answer's ID.
     */
    messageId: string;
    /**
     * What the panel says of the answer.
     */
    messageMetadata: ConversationMessageMetadata;
    type: 'start';
}
/**
 * The start of a step, one call of the model.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "StartStepChunk".
 */
export interface StartStepChunk {
    type: 'start-step';
}
/**
 * The start of a text.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "TextStartChunk".
 */
export interface TextStartChunk {
    /**
     * The text's ID in the message.
     */
    id: string;
    type: 'text-start';
}
/**
 * What comes next in a text.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "TextDeltaChunk".
 */
export interface TextDeltaChunk {
    /**
     * What comes next.
     */
    delta: string;
    /**
     * The text's ID.
     */
    id: string;
    type: 'text-delta';
}
/**
 * The end of a text.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "TextEndChunk".
 */
export interface TextEndChunk {
    /**
     * The text's ID.
     */
    id: string;
    type: 'text-end';
}
/**
 * A call of a tool, as the model makes it.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ToolInputAvailableChunk".
 */
export interface ToolInputAvailableChunk {
    /**
     * The browser has no type for the tool.
     */
    dynamic: true;
    /**
     * The arguments that the model sent.
     */
    input: {};
    /**
     * What the call does, in the user's words.
     */
    title?: string;
    /**
     * The call's ID.
     */
    toolCallId: string;
    /**
     * The tool's wire name.
     */
    toolName: string;
    type: 'tool-input-available';
}
/**
 * A call that waits for the user.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ToolApprovalRequestChunk".
 */
export interface ToolApprovalRequestChunk {
    /**
     * What the user is asked to approve.
     */
    approvalDescriptor: Proposal;
    /**
     * The proposal's ID.
     */
    approvalId: string;
    /**
     * The call's ID.
     */
    toolCallId: string;
    type: 'tool-approval-request';
}
/**
 * The user's answer to a call that waited, which a replay of the message holds too.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ToolApprovalResponseChunk".
 */
export interface ToolApprovalResponseChunk {
    /**
     * The proposal's ID.
     */
    approvalId: string;
    /**
     * Whether it may run.
     */
    approved: boolean;
    /**
     * What the user said as they declined.
     */
    reason?: string;
    type: 'tool-approval-response';
}
/**
 * The end of a call.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ToolOutputAvailableChunk".
 */
export interface ToolOutputAvailableChunk {
    /**
     * What the user reads of its result.
     */
    output: ToolOutput;
    /**
     * The call's ID.
     */
    toolCallId: string;
    type: 'tool-output-available';
}
/**
 * A call that failed or was refused.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ToolOutputErrorChunk".
 */
export interface ToolOutputErrorChunk {
    /**
     * Why it did nothing.
     */
    errorText: string;
    /**
     * The call's ID.
     */
    toolCallId: string;
    type: 'tool-output-error';
}
/**
 * A call that the user declined.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ToolOutputDeniedChunk".
 */
export interface ToolOutputDeniedChunk {
    /**
     * The call's ID.
     */
    toolCallId: string;
    type: 'tool-output-denied';
}
/**
 * A change of what the panel says of the answer, such as its status.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "MessageMetadataChunk".
 */
export interface MessageMetadataChunk {
    /**
     * All of it.
     */
    messageMetadata: ConversationMessageMetadata;
    type: 'message-metadata';
}
/**
 * The provider asked the run to wait before it asks again, as on a rate limit or an overload, in the protocol's transient data part, which no message keeps. The step's own chunks follow once it answers, or `error`.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "WaitChunk".
 */
export interface WaitChunk {
    data: {
        /**
         * How long the run waits before it asks again.
         */
        seconds: number;
    };
    transient: true;
    type: 'data-wait';
}
/**
 * What the provider received of a call, `GET {conversation}/calls/{call}`, which answers while the panel keeps it.
 *
 * This interface was referenced by `HalogenContractV1Assistant`'s JSON-Schema
 * via the `definition` "ToolCallRecord".
 */
export interface ToolCallRecord {
    /**
     * The arguments that the model sent.
     */
    input: {};
    /**
     * What the model read.
     */
    result: unknown;
    /**
     * The tool's wire name.
     */
    toolName: string;
}
/**
 * The channels that the panel broadcasts on, by pattern. `{panel}` is the panel's path without its slashes, `root` for `/`, after its domain and `;` when it has one, and under a tenant followed by `.{tenant}`; `{resource}` is the resource's slug, a cluster's `/` written `;`; `{key}` is a record's primary key, and a record whose key holds a dot has no channel of its own. The private channels take the `private-` prefix, which the names here leave out.
 *
 * This interface was referenced by `HalogenContractV1Broadcast`'s JSON-Schema
 * via the `definition` "BroadcastChannel".
 */
export type BroadcastChannel = string;
/**
 * The names that the panel's broadcasts arrive under, each with its payload: `RecordsChanged` a `RecordsChanged`, `DiscussionChanged` a `DiscussionChanged`, `halogen.notification` a `Notification`, `halogen.queued-run` a `QueuedRunProgress`, `halogen.navigation-badges` a `NavigationBadgesChanged`, `halogen.collaboration` a `CollaborationUpdated`, and the client events that browsers send each other, `client-focus` a `FieldFocus` and `client-awareness` a `CaretAwareness`. A presence channel's member info is a `PresenceMember`. A host's own event, which a list, a widget or the navigation's badges follow on a channel of the host's (`live_on_channel`), arrives under the host's name for it with a payload that the contract doesn't describe: it reaches the renderer through the page's live props alone, and a list counts each one as one change, since it names no record.
 *
 * This interface was referenced by `HalogenContractV1Broadcast`'s JSON-Schema
 * via the `definition` "BroadcastEvent".
 */
export type BroadcastEvent =
    | 'RecordsChanged'
    | 'DiscussionChanged'
    | 'halogen.notification'
    | 'halogen.queued-run'
    | 'halogen.navigation-badges'
    | 'halogen.collaboration'
    | 'client-focus'
    | 'client-awareness';

/**
 * The channels that the panel broadcasts on, the names its events arrive under, and their payloads.
 */
export interface HalogenContractV1Broadcast {
    [k: string]: unknown;
}
/**
 * The carets of a collaborative field's editors, which each browser sends the others on the field's channel.
 *
 * This interface was referenced by `HalogenContractV1Broadcast`'s JSON-Schema
 * via the `definition` "CaretAwareness".
 */
export interface CaretAwareness {
    /**
     * An update of Yjs's awareness protocol, in base64.
     */
    update: string;
}
/**
 * Whether the draft took an update. One that it didn't take, an initial update of a document that
 * has a draft, or an update of a document whose draft is gone, tells the browser to sync again.
 *
 * This interface was referenced by `HalogenContractV1Broadcast`'s JSON-Schema
 * via the `definition` "CollaborationAccepted".
 */
export interface CollaborationAccepted {
    /**
     * Whether the draft took the update.
     */
    accepted: boolean;
}
/**
 * A collaborative document's draft, which `GET {record}/fields/{name}/collaboration` answers:
 * with `?state_vector=`, a Yjs state vector in base64, what the draft holds beyond it, or else the
 * whole draft.
 *
 * This interface was referenced by `HalogenContractV1Broadcast`'s JSON-Schema
 * via the `definition` "CollaborationSync".
 */
export interface CollaborationSync {
    /**
     * The update, in Yjs's first encoding and base64, or `null` when the document has no draft yet.
     */
    update: string | null;
}
/**
 * An update of a collaborative document that a browser sends: `POST
 * {record}/fields/{name}/collaboration`, which `CollaborationAccepted` answers.
 *
 * This interface was referenced by `HalogenContractV1Broadcast`'s JSON-Schema
 * via the `definition` "CollaborationUpdate".
 */
export interface CollaborationUpdate {
    /**
     * Whether the update is the document's first content, from the field's saved value, which
     * starts its draft unless another browser started it first.
     */
    initial?: boolean;
    /**
     * The update, in Yjs's first encoding and base64.
     */
    update: string;
}
/**
 * What the others' browsers hear of an update that a browser sent, as the message
 * `halogen.collaboration` on the document's channel: the update itself while it is small, or
 * `null` for one too big for a broadcast, which each browser then fetches as `CollaborationSync`
 * by its state vector.
 *
 * This interface was referenced by `HalogenContractV1Broadcast`'s JSON-Schema
 * via the `definition` "CollaborationUpdated".
 */
export interface CollaborationUpdated {
    /**
     * The update, in Yjs's first encoding and base64.
     */
    update: string | null;
}
/**
 * The event `DiscussionChanged`: a message of a discussion was posted, edited or deleted, on the channel of the discussion's record or resource. Each page that shows the discussion reloads it.
 *
 * This interface was referenced by `HalogenContractV1Broadcast`'s JSON-Schema
 * via the `definition` "DiscussionChanged".
 */
export interface DiscussionChanged {
    /**
     * The message's ID.
     */
    message: string;
}
/**
 * What a post or an edit answers: the message as its author sees it, and the users whom it
 * mentioned and who weren't notified, since they may not read the discussion, or don't exist, by the
 * IDs that the request sent.
 *
 * This interface was referenced by `HalogenContractV1Broadcast`'s JSON-Schema
 * via the `definition` "DiscussionPosted".
 */
export interface DiscussionPosted {
    /**
     * The message.
     */
    message: DiscussionMessage;
    /**
     * The mentioned users who weren't notified.
     */
    unnotified: RecordKey[];
}
/**
 * What a form tells the others on its record's presence channel as the user moves between its
 * fields: the path of the field they are in, or none once they leave it, and never its value.
 *
 * This interface was referenced by `HalogenContractV1Broadcast`'s JSON-Schema
 * via the `definition` "FieldFocus".
 */
export interface FieldFocus {
    /**
     * The field's path, such as `title`.
     */
    path: string | null;
}
/**
 * A user on a record's presence channel, as the others who have the record open see them: what the
 * panel shows of them, never their email address.
 *
 * This interface was referenced by `HalogenContractV1Broadcast`'s JSON-Schema
 * via the `definition` "PresenceMember".
 */
export interface PresenceMember {
    /**
     * The URL of the user's avatar, when they have one.
     */
    avatarUrl: string | null;
    /**
     * The ID that the session stores.
     */
    id: RecordKey;
    /**
     * The user's name.
     */
    name: string;
}
/**
 * The event `halogen.navigation-badges` on the panel's navigation channel: a write changed records of a resource that has a navigation badge, and each browser reloads its badges, which the server counts under its user's own checks. It names nothing, so that a user who can't see the resource learns no more than that a badge may have changed. A run on many records tells of them once.
 *
 * This interface was referenced by `HalogenContractV1Broadcast`'s JSON-Schema
 * via the `definition` "NavigationBadgesChanged".
 */
export interface NavigationBadgesChanged {}
/**
 * The event `halogen.queued-run` on the user's channel: a queued run of theirs moved on, and the pages reload its progress.
 *
 * This interface was referenced by `HalogenContractV1Broadcast`'s JSON-Schema
 * via the `definition` "QueuedRunProgress".
 */
export interface QueuedRunProgress {
    /**
     * The run's ID, as in `queuedRuns`.
     */
    id: string;
}
/**
 * The event `RecordsChanged` of a write of a resource's records, on the resource's channel and each record's: the IDs of the records and of the user who wrote them alone, which each browser reloads under its user's policy. A single write tells of its record at once; a run on many records, a chunk of an import or a reorder tells of up to a hundred records in each event, each record once, and a record that it deleted as deleted alone.
 *
 * This interface was referenced by `HalogenContractV1Broadcast`'s JSON-Schema
 * via the `definition` "RecordsChanged".
 */
export interface RecordsChanged {
    /**
     * The panel's path, such as `/admin`, after its domain when it has one.
     */
    panel: string;
    /**
     * The segment of the tenant that the write was under, in a panel with tenants.
     */
    tenant: string | null;
    /**
     * The resource's slug.
     */
    resource: string;
    /**
     * The primary keys of the records, from one to a hundred.
     */
    keys: RecordKey[];
    actor: RecordKey;
    /**
     * Whether the write deleted the records.
     */
    deleted: boolean;
}
/**
 * The shape of a catalog of the panel's messages.
 */
export interface HalogenContractV1Catalog {
    [k: string]: unknown;
}
/**
 * A catalog of the panel's messages, such as Halogen's `en`: each message by its key, dotted lowercase segments, such as `layout.back`. A message holds `:name` placeholders. A plural message is one key per CLDR plural category of its locale, `key.one`, `key.other` and the rest, and `key.other` is always among them.
 *
 * This interface was referenced by `HalogenContractV1Catalog`'s JSON-Schema
 * via the `definition` "Catalog".
 */
export interface Catalog {
    [k: string]: string;
}
/**
 * Validation errors, Precognition's statuses and headers, the errors of a JSON request and the problems of the panel's HTTP API.
 */
export interface HalogenContractV1Errors {
    [k: string]: unknown;
}
/**
 * The body of an error to a JSON request, such as a `403`, a `404` or a `429`: its message. A `403` for a missing or stale CSRF token carries the header `X-CSRF-Error: token-mismatch`; an Inertia visit gets a `303` back to its page instead, with the toast `errors.expired` in its flash. A `401` tells that nobody is logged in, as once the session has ended: every request for JSON gets it, and so does an Inertia visit that writes or that the page sends by itself, such as a poll, so that the renderer can keep the page. A visit that the user starts leads to the login page instead. A `401` past the panel's `idleTimeout`, or past the end of the login that `loginSecondsLeft` counts to, has the `reason` `idle`, and the renderer leaves the page for the login even over a form that isn't saved.
 *
 * This interface was referenced by `HalogenContractV1Errors`'s JSON-Schema
 * via the `definition` "ErrorResponse".
 */
export interface ErrorResponse {
    message: string;
    reason?: 'idle';
}
/**
 * The header of an undo that failed, by its lowercase name. Without it, the undo can't run again.
 *
 * This interface was referenced by `HalogenContractV1Errors`'s JSON-Schema
 * via the `definition` "UndoHeaders".
 */
export interface UndoHeaders {
    /**
     * The failure left nothing written, and the same URL runs the undo again until its offer ends.
     */
    'halogen-undo'?: 'kept';
}
/**
 * The headers of Precognition (D29) on a save's `store` and `update` routes, by their lowercase names. The request sends `Precognition: true`, and `Precognition-Validate-Only` to validate only the fields it names, joined by commas. Every answer carries `Precognition: true`: a `204` with `Precognition-Success: true` when the fields are valid, and otherwise what the save would answer, such as a `403`, or a `422` with a `ValidationErrorResponse`. A `204` to a request that validates exactly a wizard step's fields carries `Halogen-Form-State` when the step's `after_validation` ran.
 *
 * This interface was referenced by `HalogenContractV1Errors`'s JSON-Schema
 * via the `definition` "PrecognitionHeaders".
 */
export interface PrecognitionHeaders {
    precognition: 'true';
    /**
     * The paths of the fields, such as `title` or an item's `speakers.1.name`. Each covers itself and what is under it, so `speakers` covers `speakers.1.name`, and the answer holds the errors of what they cover.
     */
    'precognition-validate-only'?: string;
    'precognition-success'?: 'true';
    /**
     * What the step's `after_validation` changed of the form's state, a `FormStatePatch` (`./schema.schema.json#/$defs/FormStatePatch`) as JSON percent-encoded with every byte but an ASCII letter or digit escaped, since a `204` has no body.
     */
    'halogen-form-state'?: string;
}
/**
 * The body of an error of the panel's HTTP API, RFC 9457's problem details as `application/problem+json`. It has no `type`, which means `about:blank`, so its `title` is the reason phrase of its `status`. A client error carries its message as `detail`; a `422` carries one entry of `errors` per failed input; and a `412` carries the record as it is now in `record`, with its `ETag` as a header. A `401` and a `403` for a missing scope carry `WWW-Authenticate`, and a `429` `Retry-After`.
 *
 * This interface was referenced by `HalogenContractV1Errors`'s JSON-Schema
 * via the `definition` "Problem".
 */
export interface Problem {
    title: string;
    status: number;
    detail?: string;
    /**
     * @minItems 1
     */
    errors?: [ProblemError, ...ProblemError[]];
    record?: ResourceRecord;
}
/**
 * An input of a request to the panel's HTTP API that failed, with its first message as `detail` and its JSON Pointer (RFC 6901) into the request's body as `pointer`, such as `/title`, `/speakers/0/name` or an action's `/input/note`. An entry without a pointer is a failure that no input fits.
 *
 * This interface was referenced by `HalogenContractV1Errors`'s JSON-Schema
 * via the `definition` "ProblemError".
 */
export interface ProblemError {
    detail: string;
    pointer?: string;
}
/**
 * The body of a `422` to a JSON or Precognition request: the first message, and every message of each field by its path.
 *
 * This interface was referenced by `HalogenContractV1Errors`'s JSON-Schema
 * via the `definition` "ValidationErrorResponse".
 */
export interface ValidationErrorResponse {
    message: string;
    errors: {
        /**
         * @minItems 1
         */
        [k: string]: [string, ...string[]];
    };
}
/**
 * The `errors` prop of a page after a save that failed validation: the first message of each field, by its path, such as `title` or a repeater item's `speakers.0.name`.
 *
 * This interface was referenced by `HalogenContractV1Errors`'s JSON-Schema
 * via the `definition` "ValidationErrors".
 */
export interface ValidationErrors {
    [k: string]: string;
}
/**
 * What a request flashes to the page it leads to: toasts, a save's conflict, a URL to open, a select's option, recovery codes, revealed values and an undone call of the assistant.
 */
export interface HalogenContractV1Flash {
    [k: string]: unknown;
}
/**
 * A save that another user's save overtook: nothing was written, and the form merges the current
 * values of the record, or of the page, field by field.
 *
 * This interface was referenced by `HalogenContractV1Flash`'s JSON-Schema
 * via the `definition` "Conflict".
 */
export interface Conflict {
    /**
     * The current values of the fields that the form shows, by column.
     */
    theirs: {
        [k: string]: unknown;
    };
    /**
     * The current version, which the next save sends in `If-Match`.
     */
    version: RecordVersion;
}
/**
 * The flash data a page receives after a redirect, by key.
 *
 * This interface was referenced by `HalogenContractV1Flash`'s JSON-Schema
 * via the `definition` "Flash".
 */
export interface Flash {
    /**
     * The save that another save overtook, which the form merges.
     */
    conflict?: Conflict;
    /**
     * The file that an action's run made, which the page opens over itself when it names a
     * `viewer` and downloads otherwise.
     */
    file?: FileDetails;
    /**
     * The drawings of the icons that the toasts name.
     */
    iconNodes?: IconNodes;
    /**
     * The URL that an action's run opens in a new tab, while the page stays.
     */
    openUrl?: string;
    /**
     * The option of the related record that a select's option form created or edited, which the
     * select chooses or relabels.
     */
    option?: SelectOption;
    /**
     * The recovery codes that setting app authentication up, or replacing the codes, just made,
     * which the page shows this once.
     */
    recoveryCodes?: string[];
    /**
     * The values that an action's run reveals, which the page shows this once in a dialog.
     */
    revealedValues?: RevealedValues;
    /**
     * The toasts to show, in the order the request sent them, such as a save's "Created" and the
     * toast of the resource's `after_create` hook beside it.
     */
    toasts?: Notification[];
    /**
     * The assistant's call whose run the request undid, which the open conversation marks.
     */
    undone?: UndoneCall;
}
/**
 * The values that an action's run shows once, such as a key that it just made. Nothing keeps them:
 * no notification, log or answer to a program has them, and neither does the next page.
 *
 * This interface was referenced by `HalogenContractV1Flash`'s JSON-Schema
 * via the `definition` "RevealedValues".
 */
export interface RevealedValues {
    /**
     * The sentence under the title, in place of the one that asks the user to copy the values now.
     */
    description?: string;
    /**
     * The dialog's title.
     */
    title: string;
    /**
     * The values, in order.
     *
     * @minItems 1
     */
    values: [RevealedValue, ...RevealedValue[]];
}
/**
 * A value that an action's run reveals, beside a button that copies it.
 *
 * This interface was referenced by `HalogenContractV1Flash`'s JSON-Schema
 * via the `definition` "RevealedValue".
 */
export interface RevealedValue {
    /**
     * What the value is, such as "API key".
     */
    label: string;
    value: string;
}
/**
 * A call of the assistant whose run the user undid.
 *
 * This interface was referenced by `HalogenContractV1Flash`'s JSON-Schema
 * via the `definition` "UndoneCall".
 */
export interface UndoneCall {
    /**
     * The conversation that the call belongs to.
     */
    conversationId: string;
    /**
     * The call, as its message names it.
     */
    toolCallId: string;
    undone: UndoneRun;
}
/**
 * A lucide icon, by its kebab-case name, or a custom one, as `custom:<name>` with a kebab-case name: one that an icon set draws, whose name starts with the set's ID, or one that the host's asset module registers.
 *
 * This interface was referenced by `HalogenContractV1Icons`'s JSON-Schema
 * via the `definition` "Icon".
 */
export type Icon = LucideIcon | `custom:${string}`;
/**
 * A lucide icon of the release `LucideVersion`, by its kebab-case name: a key of that release's `lucide-static` package's `icon-nodes.json`.
 *
 * This interface was referenced by `HalogenContractV1Icons`'s JSON-Schema
 * via the `definition` "LucideIcon".
 */
export type LucideIcon =
    | 'a-arrow-down'
    | 'a-arrow-up'
    | 'a-large-small'
    | 'activity'
    | 'ad'
    | 'air-vent'
    | 'airplay'
    | 'alarm-clock'
    | 'alarm-clock-check'
    | 'alarm-clock-minus'
    | 'alarm-clock-off'
    | 'alarm-clock-plus'
    | 'alarm-smoke'
    | 'align-center-horizontal'
    | 'align-center-vertical'
    | 'align-end-horizontal'
    | 'align-end-vertical'
    | 'align-horizontal-distribute-center'
    | 'align-horizontal-distribute-end'
    | 'align-horizontal-distribute-start'
    | 'align-horizontal-justify-center'
    | 'align-horizontal-justify-end'
    | 'align-horizontal-justify-start'
    | 'align-horizontal-space-around'
    | 'align-horizontal-space-between'
    | 'align-start-horizontal'
    | 'align-start-vertical'
    | 'align-vertical-distribute-center'
    | 'align-vertical-distribute-end'
    | 'align-vertical-distribute-start'
    | 'align-vertical-justify-center'
    | 'align-vertical-justify-end'
    | 'align-vertical-justify-start'
    | 'align-vertical-space-around'
    | 'align-vertical-space-between'
    | 'ambulance'
    | 'ampersand'
    | 'ampersands'
    | 'amphora'
    | 'anchor'
    | 'angle'
    | 'antenna'
    | 'anvil'
    | 'aperture'
    | 'app-window'
    | 'app-window-mac'
    | 'app-window-mac-minus'
    | 'app-window-mac-plus'
    | 'app-window-mac-x'
    | 'app-window-minus'
    | 'app-window-plus'
    | 'app-window-x'
    | 'apple'
    | 'archive'
    | 'archive-arrow-down'
    | 'archive-arrow-up'
    | 'archive-x'
    | 'armchair'
    | 'armenian-dram'
    | 'arrow-big-down'
    | 'arrow-big-down-dash'
    | 'arrow-big-left'
    | 'arrow-big-left-dash'
    | 'arrow-big-right'
    | 'arrow-big-right-dash'
    | 'arrow-big-up'
    | 'arrow-big-up-dash'
    | 'arrow-down'
    | 'arrow-down-0-1'
    | 'arrow-down-1-0'
    | 'arrow-down-a-z'
    | 'arrow-down-from-line'
    | 'arrow-down-left'
    | 'arrow-down-narrow-wide'
    | 'arrow-down-right'
    | 'arrow-down-to-dot'
    | 'arrow-down-to-line'
    | 'arrow-down-up'
    | 'arrow-down-wide-narrow'
    | 'arrow-down-z-a'
    | 'arrow-left'
    | 'arrow-left-from-line'
    | 'arrow-left-right'
    | 'arrow-left-to-line'
    | 'arrow-right'
    | 'arrow-right-from-line'
    | 'arrow-right-left'
    | 'arrow-right-to-line'
    | 'arrow-up'
    | 'arrow-up-0-1'
    | 'arrow-up-1-0'
    | 'arrow-up-a-z'
    | 'arrow-up-down'
    | 'arrow-up-from-dot'
    | 'arrow-up-from-line'
    | 'arrow-up-left'
    | 'arrow-up-narrow-wide'
    | 'arrow-up-right'
    | 'arrow-up-to-line'
    | 'arrow-up-wide-narrow'
    | 'arrow-up-z-a'
    | 'arrows-from-axis-dashed-horizontal'
    | 'arrows-from-axis-dashed-vertical'
    | 'arrows-from-axis-horizontal'
    | 'arrows-from-axis-vertical'
    | 'arrows-to-axis-dashed-horizontal'
    | 'arrows-to-axis-dashed-vertical'
    | 'arrows-to-axis-horizontal'
    | 'arrows-to-axis-vertical'
    | 'arrows-up-from-line'
    | 'asterisk'
    | 'asterism'
    | 'astroid'
    | 'at-sign'
    | 'atom'
    | 'audio-lines'
    | 'audio-lines-off'
    | 'audio-lines-x'
    | 'audio-waveform'
    | 'avocado'
    | 'award'
    | 'axe'
    | 'axis-3d'
    | 'azerbaijani-manat'
    | 'baby'
    | 'backpack'
    | 'bacon'
    | 'badge'
    | 'badge-cent'
    | 'badge-check'
    | 'badge-dollar-sign'
    | 'badge-euro'
    | 'badge-exclamation-point'
    | 'badge-indian-rupee'
    | 'badge-info'
    | 'badge-japanese-yen'
    | 'badge-minus'
    | 'badge-off'
    | 'badge-percent'
    | 'badge-plus'
    | 'badge-pound-sterling'
    | 'badge-question-mark'
    | 'badge-russian-ruble'
    | 'badge-swiss-franc'
    | 'badge-turkish-lira'
    | 'badge-x'
    | 'baggage-claim'
    | 'balcony'
    | 'ball-wave'
    | 'balloon'
    | 'ban'
    | 'banana'
    | 'bandage'
    | 'bangladeshi-taka'
    | 'banknote'
    | 'banknote-arrow-down'
    | 'banknote-arrow-up'
    | 'banknote-check'
    | 'banknote-x'
    | 'barcode'
    | 'barrel'
    | 'baseball'
    | 'baseline'
    | 'basketball'
    | 'bath'
    | 'battery'
    | 'battery-charging'
    | 'battery-exclamation-point'
    | 'battery-full'
    | 'battery-low'
    | 'battery-medium'
    | 'battery-plus'
    | 'beach-ball'
    | 'beaker'
    | 'bean'
    | 'bean-off'
    | 'bed'
    | 'bed-double'
    | 'bed-single'
    | 'beef'
    | 'beef-off'
    | 'beer'
    | 'beer-off'
    | 'belarusian-ruble'
    | 'bell'
    | 'bell-check'
    | 'bell-dot'
    | 'bell-electric'
    | 'bell-minus'
    | 'bell-off'
    | 'bell-plus'
    | 'bell-ring'
    | 'between-horizontal-end'
    | 'between-horizontal-start'
    | 'between-vertical-end'
    | 'between-vertical-start'
    | 'biceps-flexed'
    | 'big-wave'
    | 'binary'
    | 'binoculars'
    | 'biohazard'
    | 'bird'
    | 'birdhouse'
    | 'bitcoin'
    | 'blend'
    | 'blender'
    | 'blinds'
    | 'blocks'
    | 'bluetooth'
    | 'bluetooth-connected'
    | 'bluetooth-off'
    | 'bluetooth-searching'
    | 'bolt'
    | 'bomb'
    | 'bone'
    | 'bone-fracture'
    | 'book'
    | 'book-a'
    | 'book-audio'
    | 'book-bookmark'
    | 'book-check'
    | 'book-copy'
    | 'book-dashed'
    | 'book-down'
    | 'book-exclamation-point'
    | 'book-headphones'
    | 'book-heart'
    | 'book-image'
    | 'book-key'
    | 'book-lock'
    | 'book-minus'
    | 'book-open'
    | 'book-open-check'
    | 'book-open-text'
    | 'book-plus'
    | 'book-search'
    | 'book-text'
    | 'book-type'
    | 'book-up'
    | 'book-up-2'
    | 'book-user'
    | 'book-x'
    | 'bookmark'
    | 'bookmark-check'
    | 'bookmark-minus'
    | 'bookmark-off'
    | 'bookmark-plus'
    | 'bookmark-x'
    | 'boom-box'
    | 'bot'
    | 'bot-check'
    | 'bot-message-square'
    | 'bot-minus'
    | 'bot-off'
    | 'bot-plus'
    | 'bot-x'
    | 'bottle-wine'
    | 'bow-arrow'
    | 'bowl-chopsticks'
    | 'bowling'
    | 'box'
    | 'box-dashed'
    | 'boxes'
    | 'boxes-linked'
    | 'boxing-glove'
    | 'braces'
    | 'braces-sigma'
    | 'brackets'
    | 'brain'
    | 'brain-circuit'
    | 'brain-cog'
    | 'brain-off'
    | 'brick-wall'
    | 'brick-wall-fire'
    | 'brick-wall-shield'
    | 'bridge'
    | 'briefcase'
    | 'briefcase-business'
    | 'briefcase-conveyor-belt'
    | 'briefcase-medical'
    | 'briefcase-plus'
    | 'bring-to-front'
    | 'broccoli'
    | 'broom'
    | 'broom-sparkles'
    | 'brush'
    | 'brush-cleaning'
    | 'bubbles'
    | 'bug'
    | 'bug-off'
    | 'bug-play'
    | 'bug-stop'
    | 'bug-x'
    | 'building'
    | 'building-complex'
    | 'building-complex-plus'
    | 'bus'
    | 'bus-front'
    | 'cable'
    | 'cable-car'
    | 'cake'
    | 'cake-slice'
    | 'calculator'
    | 'calendar'
    | 'calendar-1'
    | 'calendar-arrow-down'
    | 'calendar-arrow-left'
    | 'calendar-arrow-right'
    | 'calendar-arrow-up'
    | 'calendar-check'
    | 'calendar-check-2'
    | 'calendar-chevrons-left'
    | 'calendar-chevrons-right'
    | 'calendar-clock'
    | 'calendar-cog'
    | 'calendar-day-first'
    | 'calendar-day-last'
    | 'calendar-days'
    | 'calendar-dot'
    | 'calendar-fold'
    | 'calendar-heart'
    | 'calendar-minus'
    | 'calendar-minus-2'
    | 'calendar-off'
    | 'calendar-plus'
    | 'calendar-plus-2'
    | 'calendar-range'
    | 'calendar-rss'
    | 'calendar-search'
    | 'calendar-sync'
    | 'calendar-x'
    | 'calendar-x-2'
    | 'calendars'
    | 'camcorder'
    | 'camcorder-off'
    | 'camera'
    | 'camera-off'
    | 'can'
    | 'can-soda'
    | 'candy'
    | 'candy-cane'
    | 'candy-off'
    | 'cannabis'
    | 'cannabis-off'
    | 'cap'
    | 'captions'
    | 'captions-off'
    | 'car'
    | 'car-battery'
    | 'car-front'
    | 'car-plug'
    | 'car-taxi-front'
    | 'car-zap'
    | 'caravan'
    | 'card-sim'
    | 'carets-from-axis-dashed-horizontal'
    | 'carets-from-axis-dashed-vertical'
    | 'carets-from-axis-horizontal'
    | 'carets-from-axis-vertical'
    | 'carets-to-axis-dashed-horizontal'
    | 'carets-to-axis-dashed-vertical'
    | 'carets-to-axis-horizontal'
    | 'carets-to-axis-vertical'
    | 'carrot'
    | 'carton'
    | 'carton-off'
    | 'case-lower'
    | 'case-sensitive'
    | 'case-upper'
    | 'cassette-tape'
    | 'cast'
    | 'castle'
    | 'cat'
    | 'cctv'
    | 'cctv-off'
    | 'certificate'
    | 'chart-area'
    | 'chart-bar'
    | 'chart-bar-big'
    | 'chart-bar-decreasing'
    | 'chart-bar-increasing'
    | 'chart-bar-stacked'
    | 'chart-bell-curve'
    | 'chart-candlestick'
    | 'chart-column'
    | 'chart-column-big'
    | 'chart-column-decreasing'
    | 'chart-column-increasing'
    | 'chart-column-stacked'
    | 'chart-gantt'
    | 'chart-line'
    | 'chart-network'
    | 'chart-no-axes-column'
    | 'chart-no-axes-column-decreasing'
    | 'chart-no-axes-column-increasing'
    | 'chart-no-axes-combined'
    | 'chart-no-axes-gantt'
    | 'chart-pie'
    | 'chart-quadrant'
    | 'chart-radar'
    | 'chart-scatter'
    | 'chart-spline'
    | 'check'
    | 'check-check'
    | 'check-line'
    | 'cheese'
    | 'chef-hat'
    | 'cherry'
    | 'chess-bishop'
    | 'chess-king'
    | 'chess-knight'
    | 'chess-pawn'
    | 'chess-queen'
    | 'chess-rook'
    | 'chevron-down'
    | 'chevron-first'
    | 'chevron-last'
    | 'chevron-left'
    | 'chevron-right'
    | 'chevron-up'
    | 'chevrons-down'
    | 'chevrons-down-up'
    | 'chevrons-down-up-offset'
    | 'chevrons-from-axis-dashed-horizontal'
    | 'chevrons-from-axis-dashed-vertical'
    | 'chevrons-from-axis-horizontal'
    | 'chevrons-from-axis-vertical'
    | 'chevrons-left'
    | 'chevrons-left-right'
    | 'chevrons-left-right-ellipsis'
    | 'chevrons-right'
    | 'chevrons-right-left'
    | 'chevrons-right-left-offset'
    | 'chevrons-to-axis-dashed-horizontal'
    | 'chevrons-to-axis-dashed-vertical'
    | 'chevrons-to-axis-horizontal'
    | 'chevrons-to-axis-vertical'
    | 'chevrons-up'
    | 'chevrons-up-down'
    | 'chocolate-bar'
    | 'church'
    | 'cigarette'
    | 'cigarette-off'
    | 'cinema'
    | 'circle'
    | 'circle-arrow-down'
    | 'circle-arrow-down-left-exit'
    | 'circle-arrow-down-right-exit'
    | 'circle-arrow-left'
    | 'circle-arrow-right'
    | 'circle-arrow-up'
    | 'circle-arrow-up-left-exit'
    | 'circle-arrow-up-right-exit'
    | 'circle-bounce'
    | 'circle-check'
    | 'circle-check-big'
    | 'circle-chevron-down'
    | 'circle-chevron-left'
    | 'circle-chevron-right'
    | 'circle-chevron-up'
    | 'circle-chevrons-down'
    | 'circle-chevrons-left'
    | 'circle-chevrons-right'
    | 'circle-chevrons-up'
    | 'circle-dashed'
    | 'circle-dashed-check'
    | 'circle-divide'
    | 'circle-dollar-sign'
    | 'circle-dollar-sign-off'
    | 'circle-dot'
    | 'circle-dot-dashed'
    | 'circle-ellipsis'
    | 'circle-equal'
    | 'circle-euro'
    | 'circle-exclamation-point'
    | 'circle-fading-arrow-up'
    | 'circle-fading-check'
    | 'circle-fading-play'
    | 'circle-fading-plus'
    | 'circle-gauge'
    | 'circle-letter-a'
    | 'circle-letter-b'
    | 'circle-letter-c'
    | 'circle-letter-d'
    | 'circle-letter-e'
    | 'circle-letter-f'
    | 'circle-letter-g'
    | 'circle-letter-h'
    | 'circle-letter-i'
    | 'circle-letter-j'
    | 'circle-letter-k'
    | 'circle-letter-l'
    | 'circle-letter-m'
    | 'circle-letter-n'
    | 'circle-letter-o'
    | 'circle-letter-p'
    | 'circle-letter-p-off'
    | 'circle-letter-q'
    | 'circle-letter-r'
    | 'circle-letter-s'
    | 'circle-letter-t'
    | 'circle-letter-u'
    | 'circle-letter-v'
    | 'circle-letter-w'
    | 'circle-letter-x'
    | 'circle-letter-y'
    | 'circle-letter-z'
    | 'circle-list'
    | 'circle-minus'
    | 'circle-off'
    | 'circle-pause'
    | 'circle-percent'
    | 'circle-person-arms-spread'
    | 'circle-pile'
    | 'circle-play'
    | 'circle-plus'
    | 'circle-pound-sterling'
    | 'circle-power'
    | 'circle-question-mark'
    | 'circle-slash'
    | 'circle-slash-2'
    | 'circle-small'
    | 'circle-small-off'
    | 'circle-speed-lines'
    | 'circle-star'
    | 'circle-stop'
    | 'circle-user'
    | 'circle-user-round'
    | 'circle-x'
    | 'circles-small'
    | 'circuit-board'
    | 'citrus'
    | 'clapperboard'
    | 'clef-alto'
    | 'clef-bass'
    | 'clef-treble'
    | 'clipboard'
    | 'clipboard-check'
    | 'clipboard-clock'
    | 'clipboard-copy'
    | 'clipboard-list'
    | 'clipboard-minus'
    | 'clipboard-paste'
    | 'clipboard-pen'
    | 'clipboard-pen-line'
    | 'clipboard-plus'
    | 'clipboard-type'
    | 'clipboard-x'
    | 'clock'
    | 'clock-1'
    | 'clock-10'
    | 'clock-11'
    | 'clock-12'
    | 'clock-2'
    | 'clock-3'
    | 'clock-4'
    | 'clock-5'
    | 'clock-6'
    | 'clock-7'
    | 'clock-8'
    | 'clock-9'
    | 'clock-arrow-down'
    | 'clock-arrow-left'
    | 'clock-arrow-right'
    | 'clock-arrow-up'
    | 'clock-check'
    | 'clock-exclamation-point'
    | 'clock-fading'
    | 'clock-plus'
    | 'clock-x'
    | 'closed-caption'
    | 'cloud'
    | 'cloud-backup'
    | 'cloud-check'
    | 'cloud-cog'
    | 'cloud-download'
    | 'cloud-drizzle'
    | 'cloud-exclamation-point'
    | 'cloud-fog'
    | 'cloud-hail'
    | 'cloud-lightning'
    | 'cloud-moon'
    | 'cloud-moon-rain'
    | 'cloud-off'
    | 'cloud-rain'
    | 'cloud-rain-wind'
    | 'cloud-snow'
    | 'cloud-sun'
    | 'cloud-sun-rain'
    | 'cloud-sync'
    | 'cloud-upload'
    | 'cloudy'
    | 'clover'
    | 'club'
    | 'code'
    | 'code-xml'
    | 'coffee'
    | 'cog'
    | 'coins'
    | 'columns-2'
    | 'columns-2-plus-left'
    | 'columns-2-plus-right'
    | 'columns-3'
    | 'columns-3-cog'
    | 'columns-4'
    | 'combine'
    | 'command'
    | 'compass'
    | 'component'
    | 'computer'
    | 'concierge-bell'
    | 'cone'
    | 'construction'
    | 'contact'
    | 'contact-round'
    | 'container'
    | 'contrast'
    | 'cookie'
    | 'cooking-pot'
    | 'copy'
    | 'copy-check'
    | 'copy-minus'
    | 'copy-plus'
    | 'copy-slash'
    | 'copy-x'
    | 'copyleft'
    | 'corner-down-left'
    | 'corner-down-right'
    | 'corner-left-down'
    | 'corner-left-up'
    | 'corner-right-down'
    | 'corner-right-up'
    | 'corner-up-left'
    | 'corner-up-right'
    | 'cpu'
    | 'cpu-ai'
    | 'creative-commons'
    | 'credit-card'
    | 'credit-card-check'
    | 'credit-card-minus'
    | 'credit-card-plus'
    | 'credit-card-reader'
    | 'credit-card-x'
    | 'croissant'
    | 'crop'
    | 'cross'
    | 'crosshair'
    | 'crown'
    | 'cuboid'
    | 'cup-soda'
    | 'cupcake'
    | 'currency'
    | 'cylinder'
    | 'dam'
    | 'database'
    | 'database-arrow-down'
    | 'database-arrow-up'
    | 'database-backup'
    | 'database-check'
    | 'database-cog'
    | 'database-minus'
    | 'database-plus'
    | 'database-search'
    | 'database-x'
    | 'database-zap'
    | 'decimals-arrow-left'
    | 'decimals-arrow-right'
    | 'delete'
    | 'dessert'
    | 'diagram-flow-horizontal'
    | 'diagram-flow-vertical'
    | 'diagram-sankey'
    | 'diameter'
    | 'diamond'
    | 'diamond-minus'
    | 'diamond-percent'
    | 'diamond-plus'
    | 'dice-1'
    | 'dice-2'
    | 'dice-3'
    | 'dice-4'
    | 'dice-5'
    | 'dice-6'
    | 'dices'
    | 'diff'
    | 'disc'
    | 'disc-2'
    | 'disc-3'
    | 'disc-album'
    | 'display-port'
    | 'divide'
    | 'dna'
    | 'dna-off'
    | 'dock'
    | 'dog'
    | 'doghouse'
    | 'dollar-sign'
    | 'dome'
    | 'donut'
    | 'door-closed'
    | 'door-closed-cog'
    | 'door-closed-locked'
    | 'door-closed-package'
    | 'door-open'
    | 'door-stairwell'
    | 'dot'
    | 'download'
    | 'drafting-compass'
    | 'drama'
    | 'drill'
    | 'drone'
    | 'droplet'
    | 'droplet-off'
    | 'droplets'
    | 'drum'
    | 'drumstick'
    | 'duck'
    | 'dumbbell'
    | 'ear'
    | 'ear-off'
    | 'earbuds'
    | 'earbuds-off'
    | 'earth'
    | 'earth-lock'
    | 'eclipse'
    | 'egg'
    | 'egg-crack'
    | 'egg-fried'
    | 'egg-off'
    | 'eighth-note'
    | 'eighth-notes'
    | 'eject'
    | 'elevator'
    | 'ellipse'
    | 'ellipsis'
    | 'ellipsis-vertical'
    | 'emirati-dirham'
    | 'engine'
    | 'equal'
    | 'equal-approximately'
    | 'equal-approximately-not'
    | 'equal-not'
    | 'eraser'
    | 'ethernet-port'
    | 'euro'
    | 'ev-charger'
    | 'exclamation-mark'
    | 'expand'
    | 'external-link'
    | 'eye'
    | 'eye-closed'
    | 'eye-dashed'
    | 'eye-off'
    | 'face-angry'
    | 'face-expressionless'
    | 'face-grinning'
    | 'face-neutral'
    | 'face-slightly-frowning'
    | 'face-slightly-smiling'
    | 'face-slightly-smiling-plus'
    | 'factory'
    | 'fan'
    | 'fast-forward'
    | 'faucet'
    | 'feather'
    | 'fence'
    | 'ferris-wheel'
    | 'file'
    | 'file-archive'
    | 'file-axis-3d'
    | 'file-badge'
    | 'file-box'
    | 'file-braces'
    | 'file-braces-corner'
    | 'file-chart-column'
    | 'file-chart-column-increasing'
    | 'file-chart-line'
    | 'file-chart-pie'
    | 'file-check'
    | 'file-check-corner'
    | 'file-clock'
    | 'file-code'
    | 'file-code-corner'
    | 'file-cog'
    | 'file-database'
    | 'file-diff'
    | 'file-digit'
    | 'file-down'
    | 'file-exclamation-point'
    | 'file-headphone'
    | 'file-heart'
    | 'file-image'
    | 'file-input'
    | 'file-key'
    | 'file-lock'
    | 'file-minus'
    | 'file-minus-corner'
    | 'file-music'
    | 'file-output'
    | 'file-pen'
    | 'file-pen-line'
    | 'file-play'
    | 'file-plus'
    | 'file-plus-corner'
    | 'file-question-mark'
    | 'file-scan'
    | 'file-search'
    | 'file-search-corner'
    | 'file-signal'
    | 'file-sliders'
    | 'file-spreadsheet'
    | 'file-stack'
    | 'file-symlink'
    | 'file-terminal'
    | 'file-text'
    | 'file-text-sparkles'
    | 'file-type'
    | 'file-type-corner'
    | 'file-up'
    | 'file-user'
    | 'file-video-camera'
    | 'file-volume'
    | 'file-x'
    | 'file-x-corner'
    | 'files'
    | 'film'
    | 'fingerprint-pattern'
    | 'fire-extinguisher'
    | 'fish'
    | 'fish-off'
    | 'fish-symbol'
    | 'fishing-hook'
    | 'fishing-rod'
    | 'flag'
    | 'flag-off'
    | 'flag-triangle-left'
    | 'flag-triangle-right'
    | 'flame'
    | 'flame-kindling'
    | 'flashlight'
    | 'flashlight-off'
    | 'flask-conical'
    | 'flask-conical-off'
    | 'flask-round'
    | 'flower'
    | 'flower-2'
    | 'focus'
    | 'folder'
    | 'folder-archive'
    | 'folder-bookmark'
    | 'folder-box'
    | 'folder-check'
    | 'folder-clock'
    | 'folder-closed'
    | 'folder-code'
    | 'folder-cog'
    | 'folder-dot'
    | 'folder-down'
    | 'folder-git'
    | 'folder-git-2'
    | 'folder-heart'
    | 'folder-input'
    | 'folder-kanban'
    | 'folder-key'
    | 'folder-lock'
    | 'folder-minus'
    | 'folder-network'
    | 'folder-open'
    | 'folder-open-dot'
    | 'folder-output'
    | 'folder-pen'
    | 'folder-plus'
    | 'folder-plus-corner'
    | 'folder-root'
    | 'folder-search'
    | 'folder-search-2'
    | 'folder-symlink'
    | 'folder-sync'
    | 'folder-tree'
    | 'folder-up'
    | 'folder-user'
    | 'folder-users'
    | 'folder-x'
    | 'folders'
    | 'football'
    | 'football-helmet'
    | 'footprints'
    | 'forklift'
    | 'form'
    | 'forward'
    | 'frame'
    | 'fuel'
    | 'fullscreen'
    | 'funnel'
    | 'funnel-plus'
    | 'funnel-x'
    | 'galaxy'
    | 'gallery-horizontal'
    | 'gallery-horizontal-end'
    | 'gallery-thumbnails'
    | 'gallery-vertical'
    | 'gallery-vertical-end'
    | 'gamepad'
    | 'gamepad-2'
    | 'gamepad-directional'
    | 'gap-horizontal'
    | 'gap-vertical'
    | 'gauge'
    | 'gavel'
    | 'gem'
    | 'georgian-lari'
    | 'germ'
    | 'germ-off'
    | 'ghost'
    | 'gift'
    | 'git-branch'
    | 'git-branch-minus'
    | 'git-branch-plus'
    | 'git-commit-horizontal'
    | 'git-commit-vertical'
    | 'git-compare'
    | 'git-compare-arrows'
    | 'git-fork'
    | 'git-graph'
    | 'git-merge'
    | 'git-merge-conflict'
    | 'git-pull-request'
    | 'git-pull-request-arrow'
    | 'git-pull-request-closed'
    | 'git-pull-request-create'
    | 'git-pull-request-create-arrow'
    | 'git-pull-request-draft'
    | 'glass-water'
    | 'glasses'
    | 'globe'
    | 'globe-ban'
    | 'globe-check'
    | 'globe-clock'
    | 'globe-code'
    | 'globe-lock'
    | 'globe-off'
    | 'globe-plus'
    | 'globe-x'
    | 'goal'
    | 'golf-ball'
    | 'gpu'
    | 'graduation-cap'
    | 'grape'
    | 'graph-hub'
    | 'graph-path'
    | 'graph-ring'
    | 'graph-star'
    | 'grid-2x2'
    | 'grid-2x2-check'
    | 'grid-2x2-plus'
    | 'grid-2x2-x'
    | 'grid-3x2'
    | 'grid-3x3'
    | 'grid-3x3-off'
    | 'grid-lines'
    | 'grid-lines-horizontal'
    | 'grid-lines-vertical'
    | 'grip'
    | 'grip-horizontal'
    | 'grip-vertical'
    | 'groceries'
    | 'group'
    | 'guitar'
    | 'guitar-electric'
    | 'half-note'
    | 'ham'
    | 'hamburger'
    | 'hammer'
    | 'hammer-ball-peen'
    | 'hand'
    | 'hand-coins'
    | 'hand-fist'
    | 'hand-grab'
    | 'hand-heart'
    | 'hand-helping'
    | 'hand-metal'
    | 'hand-platter'
    | 'hand-truck'
    | 'handbag'
    | 'handle-bottom-right'
    | 'hands-folded'
    | 'handshake'
    | 'hard-drive'
    | 'hard-drive-download'
    | 'hard-drive-upload'
    | 'hard-hat'
    | 'hash'
    | 'hat-glasses'
    | 'haze'
    | 'hd'
    | 'hdmi-port'
    | 'heading-1'
    | 'heading-2'
    | 'heading-3'
    | 'heading-4'
    | 'heading-5'
    | 'heading-6'
    | 'headphone-off'
    | 'headphones'
    | 'headset'
    | 'heart'
    | 'heart-crack'
    | 'heart-handshake'
    | 'heart-minus'
    | 'heart-off'
    | 'heart-plus'
    | 'heart-pulse'
    | 'heart-x'
    | 'heater'
    | 'helicopter'
    | 'hexagon'
    | 'highlighter'
    | 'hiking-stick'
    | 'hockey-stick'
    | 'hole'
    | 'hop'
    | 'hop-off'
    | 'hospital'
    | 'hot-air-balloon'
    | 'hotel'
    | 'hourglass'
    | 'hourglass-cog'
    | 'house'
    | 'house-arrow-left'
    | 'house-arrow-right'
    | 'house-cog'
    | 'house-crack-ground'
    | 'house-heart'
    | 'house-plug'
    | 'house-plus'
    | 'house-plus-center'
    | 'house-wifi'
    | 'houses'
    | 'ice-cream-bowl'
    | 'ice-cream-cone'
    | 'ice-skate'
    | 'id-card'
    | 'id-card-lanyard'
    | 'image'
    | 'image-down'
    | 'image-exclamation-point'
    | 'image-minus'
    | 'image-off'
    | 'image-play'
    | 'image-plus'
    | 'image-sparkles'
    | 'image-up'
    | 'image-upscale'
    | 'images'
    | 'import'
    | 'inbox'
    | 'indian-rupee'
    | 'infinity'
    | 'info'
    | 'inspection-panel'
    | 'italic'
    | 'iteration-ccw'
    | 'iteration-cw'
    | 'iv-bag'
    | 'jacket'
    | 'japanese-yen'
    | 'joystick'
    | 'kanban'
    | 'kayak'
    | 'kazakh-tenge'
    | 'key'
    | 'key-round'
    | 'key-square'
    | 'keyboard'
    | 'keyboard-music'
    | 'keyboard-off'
    | 'lambda'
    | 'lamp'
    | 'lamp-ceiling'
    | 'lamp-desk'
    | 'lamp-floor'
    | 'lamp-wall-down'
    | 'lamp-wall-up'
    | 'land-plot'
    | 'landmark'
    | 'languages'
    | 'laptop'
    | 'laptop-minimal'
    | 'laptop-minimal-check'
    | 'laptop-minimal-off'
    | 'laptop-minimal-x'
    | 'laser'
    | 'lasso'
    | 'lasso-select'
    | 'layer-arrow-down'
    | 'layer-arrow-up'
    | 'layers'
    | 'layers-2'
    | 'layers-arrow-down'
    | 'layers-arrow-up'
    | 'layers-minus'
    | 'layers-plus'
    | 'layout-arrow-down'
    | 'layout-arrow-right'
    | 'layout-dashboard'
    | 'layout-freeform'
    | 'layout-grid'
    | 'layout-grid-circles'
    | 'layout-grid-plus'
    | 'layout-list'
    | 'layout-panel-left'
    | 'layout-panel-top'
    | 'layout-template'
    | 'leaf'
    | 'leafy-green'
    | 'leather'
    | 'leather-off'
    | 'lectern'
    | 'lens'
    | 'lens-concave'
    | 'lens-convex'
    | 'letter-a'
    | 'letter-b'
    | 'letter-c'
    | 'letter-d'
    | 'letter-e'
    | 'letter-f'
    | 'letter-g'
    | 'letter-h'
    | 'letter-i'
    | 'letter-j'
    | 'letter-k'
    | 'letter-l'
    | 'letter-m'
    | 'letter-n'
    | 'letter-o'
    | 'letter-p'
    | 'letter-q'
    | 'letter-r'
    | 'letter-s'
    | 'letter-spacing'
    | 'letter-t'
    | 'letter-u'
    | 'letter-v'
    | 'letter-w'
    | 'letter-x'
    | 'letter-y'
    | 'letter-z'
    | 'letters'
    | 'library'
    | 'library-big'
    | 'life-buoy'
    | 'ligature'
    | 'lightbulb'
    | 'lightbulb-off'
    | 'lighthouse'
    | 'line-dot-bottom-vertical'
    | 'line-dot-left-horizontal'
    | 'line-dot-right-horizontal'
    | 'line-dot-top-vertical'
    | 'line-height'
    | 'line-squiggle'
    | 'line-style'
    | 'link'
    | 'link-broken'
    | 'link-horizontal'
    | 'link-horizontal-broken'
    | 'link-horizontal-off'
    | 'link-interlocked'
    | 'link-off'
    | 'list'
    | 'list-check'
    | 'list-checks'
    | 'list-chevrons-down-up'
    | 'list-chevrons-up-down'
    | 'list-clock'
    | 'list-collapse'
    | 'list-end'
    | 'list-filter'
    | 'list-filter-plus'
    | 'list-indent-decrease'
    | 'list-indent-increase'
    | 'list-minus'
    | 'list-music'
    | 'list-ordered'
    | 'list-plus'
    | 'list-restart'
    | 'list-sort-ascending'
    | 'list-sort-descending'
    | 'list-start'
    | 'list-todo'
    | 'list-tree'
    | 'list-video'
    | 'list-x'
    | 'list-x-corner'
    | 'loader'
    | 'loader-circle'
    | 'loader-pinwheel'
    | 'locate'
    | 'locate-fixed'
    | 'locate-off'
    | 'lock'
    | 'lock-keyhole'
    | 'lock-keyhole-open'
    | 'lock-open'
    | 'log-in'
    | 'log-out'
    | 'logs'
    | 'lollipop'
    | 'luggage'
    | 'magnet'
    | 'mail'
    | 'mail-badge'
    | 'mail-check'
    | 'mail-clock'
    | 'mail-dot'
    | 'mail-exclamation-point'
    | 'mail-minus'
    | 'mail-open'
    | 'mail-pen'
    | 'mail-plus'
    | 'mail-question-mark'
    | 'mail-search'
    | 'mail-send'
    | 'mail-x'
    | 'mailbox'
    | 'mails'
    | 'mango'
    | 'map'
    | 'map-minus'
    | 'map-pin'
    | 'map-pin-check'
    | 'map-pin-check-inside'
    | 'map-pin-house'
    | 'map-pin-minus'
    | 'map-pin-minus-inside'
    | 'map-pin-off'
    | 'map-pin-pen'
    | 'map-pin-plus'
    | 'map-pin-plus-inside'
    | 'map-pin-search'
    | 'map-pin-x'
    | 'map-pin-x-inside'
    | 'map-pinned'
    | 'map-plus'
    | 'margin'
    | 'margin-bottom'
    | 'margin-horizontal'
    | 'margin-left'
    | 'margin-right'
    | 'margin-top'
    | 'margin-vertical'
    | 'mars'
    | 'mars-stroke'
    | 'martini'
    | 'maximize'
    | 'maximize-2'
    | 'medal'
    | 'megaphone'
    | 'megaphone-off'
    | 'memory-stick'
    | 'menu'
    | 'merge'
    | 'message-circle'
    | 'message-circle-check'
    | 'message-circle-code'
    | 'message-circle-dashed'
    | 'message-circle-dashed-check'
    | 'message-circle-exclamation-point'
    | 'message-circle-heart'
    | 'message-circle-more'
    | 'message-circle-off'
    | 'message-circle-plus'
    | 'message-circle-question-mark'
    | 'message-circle-reply'
    | 'message-circle-text'
    | 'message-circle-x'
    | 'message-square'
    | 'message-square-check'
    | 'message-square-code'
    | 'message-square-dashed'
    | 'message-square-diff'
    | 'message-square-dot'
    | 'message-square-exclamation-point'
    | 'message-square-heart'
    | 'message-square-lock'
    | 'message-square-more'
    | 'message-square-off'
    | 'message-square-plus'
    | 'message-square-quote'
    | 'message-square-reply'
    | 'message-square-share'
    | 'message-square-text'
    | 'message-square-x'
    | 'messages-circle'
    | 'messages-square'
    | 'metronome'
    | 'mic'
    | 'mic-audio-lines'
    | 'mic-off'
    | 'mic-signal'
    | 'mic-vocal'
    | 'microchip'
    | 'microscope'
    | 'microwave'
    | 'midi-port'
    | 'milestone'
    | 'milk'
    | 'milk-off'
    | 'minimize'
    | 'minimize-2'
    | 'minus'
    | 'mirror-rectangular'
    | 'mirror-round'
    | 'monitor'
    | 'monitor-activity'
    | 'monitor-check'
    | 'monitor-cloud'
    | 'monitor-cog'
    | 'monitor-dot'
    | 'monitor-down'
    | 'monitor-off'
    | 'monitor-pause'
    | 'monitor-pc'
    | 'monitor-play'
    | 'monitor-smartphone'
    | 'monitor-speaker'
    | 'monitor-stop'
    | 'monitor-up'
    | 'monitor-x'
    | 'moon'
    | 'moon-star'
    | 'mop'
    | 'mop-sparkles'
    | 'moped'
    | 'mosque'
    | 'motorbike'
    | 'mound-shovel'
    | 'mountain'
    | 'mountain-snow'
    | 'mouse'
    | 'mouse-left'
    | 'mouse-off'
    | 'mouse-pointer'
    | 'mouse-pointer-2'
    | 'mouse-pointer-2-off'
    | 'mouse-pointer-ban'
    | 'mouse-pointer-click'
    | 'mouse-right'
    | 'mouth'
    | 'mouth-off'
    | 'move'
    | 'move-3d'
    | 'move-diagonal'
    | 'move-diagonal-2'
    | 'move-down'
    | 'move-down-left'
    | 'move-down-right'
    | 'move-horizontal'
    | 'move-left'
    | 'move-right'
    | 'move-up'
    | 'move-up-left'
    | 'move-up-right'
    | 'move-vertical'
    | 'navigation'
    | 'navigation-off'
    | 'navigation-vertical'
    | 'navigation-vertical-off'
    | 'nepali-rupee'
    | 'network'
    | 'newspaper'
    | 'nfc'
    | 'nigerian-naira'
    | 'non-binary'
    | 'notebook'
    | 'notebook-dot'
    | 'notebook-pen'
    | 'notebook-tabs'
    | 'notebook-text'
    | 'notepad-text'
    | 'notepad-text-dashed'
    | 'numbers'
    | 'nut'
    | 'nut-off'
    | 'octagon'
    | 'octagon-exclamation-point'
    | 'octagon-minus'
    | 'octagon-pause'
    | 'octagon-x'
    | 'omega'
    | 'opacity'
    | 'option'
    | 'orbit'
    | 'origami'
    | 'package'
    | 'package-2'
    | 'package-arrow-bend-up-left'
    | 'package-check'
    | 'package-minus'
    | 'package-open'
    | 'package-pen'
    | 'package-plus'
    | 'package-question-mark'
    | 'package-search'
    | 'package-x'
    | 'paint-bucket'
    | 'paint-gun'
    | 'paint-roller'
    | 'paintbrush'
    | 'paintbrush-vertical'
    | 'palette'
    | 'panda'
    | 'panel-bottom'
    | 'panel-bottom-close'
    | 'panel-bottom-dashed'
    | 'panel-bottom-open'
    | 'panel-left'
    | 'panel-left-close'
    | 'panel-left-dashed'
    | 'panel-left-open'
    | 'panel-left-right-dashed'
    | 'panel-right'
    | 'panel-right-close'
    | 'panel-right-dashed'
    | 'panel-right-open'
    | 'panel-top'
    | 'panel-top-bottom-dashed'
    | 'panel-top-close'
    | 'panel-top-dashed'
    | 'panel-top-open'
    | 'panels-left-bottom'
    | 'panels-right-bottom'
    | 'panels-top-left'
    | 'paper-bag'
    | 'paperclip'
    | 'parallelogram'
    | 'parasol'
    | 'parentheses'
    | 'park'
    | 'parking-meter'
    | 'party-popper'
    | 'pause'
    | 'paw-print'
    | 'pc-case'
    | 'pen'
    | 'pen-line'
    | 'pen-off'
    | 'pen-tool'
    | 'pencil'
    | 'pencil-line'
    | 'pencil-off'
    | 'pencil-ruler'
    | 'pencil-sparkles'
    | 'pentagon'
    | 'percent'
    | 'perfume-bottle'
    | 'person'
    | 'person-arms-spread'
    | 'person-cycling'
    | 'person-ellipse'
    | 'person-height'
    | 'person-running'
    | 'person-sitting'
    | 'person-swimming'
    | 'person-walking'
    | 'person-walking-cane'
    | 'person-walking-stick'
    | 'person-wheelchair'
    | 'person-wheelchair-mobility'
    | 'persons-holding-hands'
    | 'phi'
    | 'philippine-peso'
    | 'phone'
    | 'phone-call'
    | 'phone-forwarded'
    | 'phone-incoming'
    | 'phone-log'
    | 'phone-missed'
    | 'phone-off'
    | 'phone-outgoing'
    | 'pi'
    | 'piano'
    | 'pickaxe'
    | 'picture-in-picture'
    | 'picture-in-picture-2'
    | 'piggy-bank'
    | 'pilcrow'
    | 'pilcrow-left'
    | 'pilcrow-right'
    | 'pill'
    | 'pill-bottle'
    | 'pin'
    | 'pin-off'
    | 'pipette'
    | 'pizza'
    | 'plane'
    | 'plane-landing'
    | 'plane-off'
    | 'plane-takeoff'
    | 'plant-pot'
    | 'play'
    | 'play-off'
    | 'playing-card'
    | 'playing-cards'
    | 'playing-cards-fan'
    | 'plug'
    | 'plug-2'
    | 'plug-zap'
    | 'plus'
    | 'pocket-knife'
    | 'podium'
    | 'pointer'
    | 'pointer-off'
    | 'popcorn'
    | 'popsicle'
    | 'pound-sterling'
    | 'power'
    | 'power-off'
    | 'presentation'
    | 'printer'
    | 'printer-3d'
    | 'printer-check'
    | 'printer-x'
    | 'projector'
    | 'proportions'
    | 'puzzle'
    | 'pyramid'
    | 'qr-code'
    | 'question-mark'
    | 'quote'
    | 'rabbit'
    | 'radar'
    | 'radiation'
    | 'radical'
    | 'radio'
    | 'radio-off'
    | 'radio-receiver'
    | 'radio-tower'
    | 'radius'
    | 'rainbow'
    | 'rat'
    | 'ratio'
    | 'receipt'
    | 'receipt-cent'
    | 'receipt-euro'
    | 'receipt-indian-rupee'
    | 'receipt-japanese-yen'
    | 'receipt-pound-sterling'
    | 'receipt-russian-ruble'
    | 'receipt-swiss-franc'
    | 'receipt-text'
    | 'receipt-turkish-lira'
    | 'rectangle-circle'
    | 'rectangle-ellipsis'
    | 'rectangle-goggles'
    | 'rectangle-horizontal'
    | 'rectangle-horizontal-play'
    | 'rectangle-horizontal-plus'
    | 'rectangle-vertical'
    | 'rectangle-vertical-arrow-down'
    | 'recycle'
    | 'redo'
    | 'redo-2'
    | 'redo-dot'
    | 'refresh-ccw'
    | 'refresh-ccw-dot'
    | 'refresh-cw'
    | 'refresh-cw-off'
    | 'refrigerator'
    | 'regex'
    | 'remove-formatting'
    | 'repeat'
    | 'repeat-1'
    | 'repeat-2'
    | 'repeat-off'
    | 'replace'
    | 'replace-all'
    | 'reply'
    | 'reply-all'
    | 'rewind'
    | 'ribbon'
    | 'road'
    | 'robot-arm'
    | 'robot-vacuum'
    | 'rocket'
    | 'rocking-chair'
    | 'roller-coaster'
    | 'rose'
    | 'rotate-3d'
    | 'rotate-ccw'
    | 'rotate-ccw-clock'
    | 'rotate-ccw-key'
    | 'rotate-ccw-square'
    | 'rotate-cw'
    | 'rotate-cw-clock'
    | 'rotate-cw-fading-clock'
    | 'rotate-cw-square'
    | 'route'
    | 'route-arrow-right'
    | 'route-off'
    | 'router'
    | 'rows-2'
    | 'rows-2-plus-bottom'
    | 'rows-2-plus-top'
    | 'rows-3'
    | 'rows-4'
    | 'rss'
    | 'rugby-ball'
    | 'ruler'
    | 'ruler-dimension-line'
    | 'russian-ruble'
    | 'sailboat'
    | 'salad'
    | 'sandwich'
    | 'satellite'
    | 'satellite-dish'
    | 'saudi-riyal'
    | 'save'
    | 'save-all'
    | 'save-check'
    | 'save-off'
    | 'save-pen'
    | 'save-plus'
    | 'scale'
    | 'scale-3d'
    | 'scaling'
    | 'scan'
    | 'scan-barcode'
    | 'scan-box'
    | 'scan-eye'
    | 'scan-face'
    | 'scan-heart'
    | 'scan-line'
    | 'scan-qr-code'
    | 'scan-search'
    | 'scan-square'
    | 'scan-text'
    | 'school'
    | 'scissors'
    | 'scissors-line-dashed'
    | 'scooter'
    | 'scratch-blocks'
    | 'screen-share'
    | 'screen-share-off'
    | 'screw'
    | 'screwdriver'
    | 'scroll'
    | 'scroll-text'
    | 'search'
    | 'search-check'
    | 'search-code'
    | 'search-exclamation-point'
    | 'search-plus'
    | 'search-slash'
    | 'search-sparkles'
    | 'search-x'
    | 'section'
    | 'send'
    | 'send-horizontal'
    | 'send-to-back'
    | 'separator-horizontal'
    | 'separator-vertical'
    | 'server'
    | 'server-cog'
    | 'server-crash'
    | 'server-nas'
    | 'server-off'
    | 'server-plus'
    | 'settings'
    | 'settings-2'
    | 'shapes'
    | 'share'
    | 'share-2'
    | 'sheet'
    | 'shell'
    | 'shelving-unit'
    | 'shield'
    | 'shield-arrow-right-enter'
    | 'shield-ban'
    | 'shield-check'
    | 'shield-cog'
    | 'shield-cog-corner'
    | 'shield-ellipsis'
    | 'shield-exclamation-point'
    | 'shield-half'
    | 'shield-house'
    | 'shield-keyhole'
    | 'shield-lock'
    | 'shield-minus'
    | 'shield-off'
    | 'shield-plus'
    | 'shield-question-mark'
    | 'shield-user'
    | 'shield-x'
    | 'ship'
    | 'ship-cargo'
    | 'ship-wheel'
    | 'shirt'
    | 'shopping-bag'
    | 'shopping-basket'
    | 'shopping-cart'
    | 'shopping-cart-minus'
    | 'shopping-cart-plus'
    | 'shovel'
    | 'shower-head'
    | 'shredder'
    | 'shrimp'
    | 'shrimp-off'
    | 'shrink'
    | 'shrub'
    | 'shuffle'
    | 'shuttlecock'
    | 'sigma'
    | 'signal'
    | 'signal-high'
    | 'signal-low'
    | 'signal-medium'
    | 'signal-zero'
    | 'signature'
    | 'signpost'
    | 'signpost-big'
    | 'siren'
    | 'siren-off'
    | 'sixteenth-notes'
    | 'skip-back'
    | 'skip-forward'
    | 'skull'
    | 'slash'
    | 'slice'
    | 'sliders-horizontal'
    | 'sliders-vertical'
    | 'smartphone'
    | 'smartphone-charging'
    | 'smartphone-nfc'
    | 'smartphone-user-round'
    | 'snail'
    | 'snowflake'
    | 'soap-dispenser-droplet'
    | 'sofa'
    | 'solar-panel'
    | 'soup'
    | 'space'
    | 'spade'
    | 'sparkle'
    | 'sparkles'
    | 'speaker'
    | 'speech'
    | 'spell-check'
    | 'spell-check-2'
    | 'spline'
    | 'spline-pointer'
    | 'split'
    | 'spool'
    | 'sport-shoe'
    | 'spotlight'
    | 'spray-can'
    | 'sprout'
    | 'square'
    | 'square-activity'
    | 'square-arrow-down'
    | 'square-arrow-down-enter'
    | 'square-arrow-down-exit'
    | 'square-arrow-down-left'
    | 'square-arrow-down-left-enter'
    | 'square-arrow-down-left-exit'
    | 'square-arrow-down-right'
    | 'square-arrow-down-right-enter'
    | 'square-arrow-down-right-exit'
    | 'square-arrow-left'
    | 'square-arrow-left-enter'
    | 'square-arrow-left-exit'
    | 'square-arrow-right'
    | 'square-arrow-right-enter'
    | 'square-arrow-right-exit'
    | 'square-arrow-up'
    | 'square-arrow-up-enter'
    | 'square-arrow-up-exit'
    | 'square-arrow-up-left'
    | 'square-arrow-up-left-enter'
    | 'square-arrow-up-left-exit'
    | 'square-arrow-up-right'
    | 'square-arrow-up-right-enter'
    | 'square-arrow-up-right-exit'
    | 'square-asterisk'
    | 'square-axis-dashed-horizontal'
    | 'square-axis-dashed-vertical'
    | 'square-axis-horizontal'
    | 'square-axis-vertical'
    | 'square-bookmark'
    | 'square-bottom-dashed-scissors'
    | 'square-chart-gantt'
    | 'square-check'
    | 'square-check-big'
    | 'square-chevron-down'
    | 'square-chevron-left'
    | 'square-chevron-right'
    | 'square-chevron-up'
    | 'square-chevrons-down'
    | 'square-chevrons-left'
    | 'square-chevrons-right'
    | 'square-chevrons-up'
    | 'square-code'
    | 'square-dashed'
    | 'square-dashed-bottom'
    | 'square-dashed-bottom-code'
    | 'square-dashed-kanban'
    | 'square-dashed-mouse-pointer'
    | 'square-dashed-plus'
    | 'square-dashed-search'
    | 'square-dashed-text'
    | 'square-dashed-top-solid'
    | 'square-dashed-x'
    | 'square-dashed-x-corner'
    | 'square-dimensions'
    | 'square-divide'
    | 'square-dot'
    | 'square-equal'
    | 'square-exclamation-point'
    | 'square-function'
    | 'square-kanban'
    | 'square-kanban-plus'
    | 'square-letter-a'
    | 'square-letter-b'
    | 'square-letter-c'
    | 'square-letter-d'
    | 'square-letter-e'
    | 'square-letter-f'
    | 'square-letter-g'
    | 'square-letter-h'
    | 'square-letter-i'
    | 'square-letter-j'
    | 'square-letter-k'
    | 'square-letter-l'
    | 'square-letter-m'
    | 'square-letter-n'
    | 'square-letter-o'
    | 'square-letter-p'
    | 'square-letter-p-off'
    | 'square-letter-q'
    | 'square-letter-r'
    | 'square-letter-s'
    | 'square-letter-t'
    | 'square-letter-u'
    | 'square-letter-v'
    | 'square-letter-w'
    | 'square-letter-x'
    | 'square-letter-y'
    | 'square-letter-z'
    | 'square-library'
    | 'square-list'
    | 'square-menu'
    | 'square-minus'
    | 'square-mouse-pointer'
    | 'square-off'
    | 'square-padding'
    | 'square-padding-bottom'
    | 'square-padding-horizontal'
    | 'square-padding-left'
    | 'square-padding-right'
    | 'square-padding-top'
    | 'square-padding-vertical'
    | 'square-pause'
    | 'square-pen'
    | 'square-percent'
    | 'square-pi'
    | 'square-pilcrow'
    | 'square-play'
    | 'square-plus'
    | 'square-plus-corner'
    | 'square-power'
    | 'square-radical'
    | 'square-round-corner'
    | 'square-scissors'
    | 'square-sigma'
    | 'square-slash'
    | 'square-sparkles'
    | 'square-square'
    | 'square-stack'
    | 'square-star'
    | 'square-stop'
    | 'square-terminal'
    | 'square-text'
    | 'square-text-align-bottom-center'
    | 'square-text-align-bottom-left'
    | 'square-text-align-bottom-right'
    | 'square-text-align-middle-center'
    | 'square-text-align-middle-left'
    | 'square-text-align-middle-right'
    | 'square-text-align-top-center'
    | 'square-text-align-top-left'
    | 'square-text-align-top-right'
    | 'square-user'
    | 'square-user-round'
    | 'square-x'
    | 'squares-exclude'
    | 'squares-intersect'
    | 'squares-subtract'
    | 'squares-unite'
    | 'squircle'
    | 'squircle-dashed'
    | 'squirrel'
    | 'stairs-arrow-down-left'
    | 'stairs-arrow-up-right'
    | 'stamp'
    | 'star'
    | 'star-check'
    | 'star-half'
    | 'star-minus'
    | 'star-off'
    | 'star-plus'
    | 'star-x'
    | 'steering-wheel'
    | 'step-back'
    | 'step-forward'
    | 'stethoscope'
    | 'sticker'
    | 'sticky-note'
    | 'sticky-note-check'
    | 'sticky-note-minus'
    | 'sticky-note-off'
    | 'sticky-note-plus'
    | 'sticky-note-x'
    | 'sticky-notes'
    | 'stone'
    | 'store'
    | 'stretch-horizontal'
    | 'stretch-vertical'
    | 'strikethrough'
    | 'stroke-line-cap-butt'
    | 'stroke-line-cap-round'
    | 'stroke-line-cap-square'
    | 'stroke-line-join-bevel'
    | 'stroke-line-join-miter'
    | 'stroke-line-join-round'
    | 'stroke-width'
    | 'subscript'
    | 'summary'
    | 'sun'
    | 'sun-dim'
    | 'sun-medium'
    | 'sun-moon'
    | 'sun-snow'
    | 'sunrise'
    | 'sunset'
    | 'superscript'
    | 'swatch-book'
    | 'swiss-franc'
    | 'switch-camera'
    | 'sword'
    | 'swords'
    | 'syringe'
    | 'table'
    | 'table-2'
    | 'table-cells-merge'
    | 'table-cells-split'
    | 'table-columns-split'
    | 'table-dictionary'
    | 'table-of-contents'
    | 'table-properties'
    | 'table-rows-split'
    | 'table-tennis'
    | 'tablet'
    | 'tablet-smartphone'
    | 'tablets'
    | 'tag'
    | 'tag-cog'
    | 'tag-plus'
    | 'tag-x'
    | 'tags'
    | 'tally-1'
    | 'tally-2'
    | 'tally-3'
    | 'tally-4'
    | 'tally-5'
    | 'tangent'
    | 'target'
    | 'telescope'
    | 'tennis-ball'
    | 'tent'
    | 'tent-tree'
    | 'terminal'
    | 'test-tube'
    | 'test-tube-diagonal'
    | 'test-tubes'
    | 'text-align-center'
    | 'text-align-end'
    | 'text-align-justify'
    | 'text-align-justify-center'
    | 'text-align-justify-end'
    | 'text-align-justify-start'
    | 'text-align-start'
    | 'text-cursor'
    | 'text-cursor-input'
    | 'text-initial'
    | 'text-pen'
    | 'text-quote'
    | 'text-search'
    | 'text-wrap'
    | 'theater'
    | 'thermometer'
    | 'thermometer-snowflake'
    | 'thermometer-sun'
    | 'thumbs-down'
    | 'thumbs-up'
    | 'tic-tac-toe'
    | 'ticket'
    | 'ticket-check'
    | 'ticket-minus'
    | 'ticket-percent'
    | 'ticket-plus'
    | 'ticket-slash'
    | 'ticket-x'
    | 'tickets'
    | 'tickets-plane'
    | 'timeline'
    | 'timer'
    | 'timer-off'
    | 'timer-reset'
    | 'toggle-left'
    | 'toggle-right'
    | 'toilet'
    | 'tombstone'
    | 'tool-case'
    | 'toolbox'
    | 'toothbrush'
    | 'toothbrush-sparkles'
    | 'tornado'
    | 'torus'
    | 'touchpad'
    | 'touchpad-off'
    | 'towel-rack'
    | 'tower-control'
    | 'toy-brick'
    | 'tractor'
    | 'traffic-cone'
    | 'trailer'
    | 'train-front'
    | 'train-front-tunnel'
    | 'train-high-speed'
    | 'train-track'
    | 'tram-front'
    | 'transgender'
    | 'trash'
    | 'trash-leaf'
    | 'trash-off'
    | 'tree-deciduous'
    | 'tree-palm'
    | 'tree-pine'
    | 'trees'
    | 'trending-down'
    | 'trending-up'
    | 'trending-up-down'
    | 'triangle'
    | 'triangle-dashed'
    | 'triangle-exclamation-point'
    | 'triangle-right'
    | 'trophy'
    | 'trowel'
    | 'truck'
    | 'truck-electric'
    | 'tube-lotion'
    | 'turkish-lira'
    | 'turntable'
    | 'turtle'
    | 'tv'
    | 'tv-minimal'
    | 'tv-minimal-play'
    | 'type'
    | 'type-outline'
    | 'umbrella'
    | 'umbrella-off'
    | 'underline'
    | 'undo'
    | 'undo-2'
    | 'undo-dot'
    | 'ungroup'
    | 'university'
    | 'unplug'
    | 'upload'
    | 'usb'
    | 'usb-c-port'
    | 'user'
    | 'user-check'
    | 'user-clock'
    | 'user-cog'
    | 'user-exclamation-point'
    | 'user-group'
    | 'user-key'
    | 'user-lock'
    | 'user-minus'
    | 'user-pen'
    | 'user-plus'
    | 'user-question-mark'
    | 'user-round'
    | 'user-round-arrow-left'
    | 'user-round-check'
    | 'user-round-clock'
    | 'user-round-cog'
    | 'user-round-exclamation-point'
    | 'user-round-group'
    | 'user-round-key'
    | 'user-round-minus'
    | 'user-round-pen'
    | 'user-round-plus'
    | 'user-round-question-mark'
    | 'user-round-search'
    | 'user-round-shield'
    | 'user-round-star'
    | 'user-round-stethoscope'
    | 'user-round-x'
    | 'user-search'
    | 'user-shield'
    | 'user-star'
    | 'user-x'
    | 'users'
    | 'users-collaboration'
    | 'users-round'
    | 'users-round-collaboration'
    | 'utensils'
    | 'utensils-crossed'
    | 'utility-pole'
    | 'van'
    | 'variable'
    | 'vault'
    | 'vector-polygon'
    | 'vector-square'
    | 'vegan'
    | 'venetian-mask'
    | 'venus'
    | 'venus-and-mars'
    | 'vibrate'
    | 'vibrate-off'
    | 'video'
    | 'video-off'
    | 'videotape'
    | 'view'
    | 'virus'
    | 'virus-off'
    | 'voicemail'
    | 'volcano'
    | 'volleyball'
    | 'volume'
    | 'volume-1'
    | 'volume-2'
    | 'volume-off'
    | 'volume-x'
    | 'vote'
    | 'wallet'
    | 'wallet-cards'
    | 'wallet-minimal'
    | 'wallpaper'
    | 'wand'
    | 'wand-sparkles'
    | 'wardrobe'
    | 'warehouse'
    | 'warehouse-waves'
    | 'washing-machine'
    | 'watch'
    | 'waves-arrow-down'
    | 'waves-arrow-up'
    | 'waves-horizontal'
    | 'waves-ladder'
    | 'waves-vertical'
    | 'waypoints'
    | 'webcam'
    | 'webcam-off'
    | 'webhook'
    | 'webhook-off'
    | 'weight'
    | 'weight-tilde'
    | 'wheat'
    | 'wheat-off'
    | 'whistle'
    | 'whole-word'
    | 'wifi'
    | 'wifi-cog'
    | 'wifi-high'
    | 'wifi-lock'
    | 'wifi-low'
    | 'wifi-off'
    | 'wifi-pen'
    | 'wifi-sync'
    | 'wifi-zero'
    | 'wind'
    | 'wind-arrow-down'
    | 'wind-arrow-up'
    | 'wine'
    | 'wine-off'
    | 'workflow'
    | 'worm'
    | 'wrench'
    | 'wrench-off'
    | 'x'
    | 'x-line-top'
    | 'zap'
    | 'zap-off'
    | 'zodiac-aquarius'
    | 'zodiac-aries'
    | 'zodiac-cancer'
    | 'zodiac-capricorn'
    | 'zodiac-gemini'
    | 'zodiac-leo'
    | 'zodiac-libra'
    | 'zodiac-ophiuchus'
    | 'zodiac-pisces'
    | 'zodiac-sagittarius'
    | 'zodiac-scorpio'
    | 'zodiac-taurus'
    | 'zodiac-virgo'
    | 'zoom-in'
    | 'zoom-out';
/**
 * A place where the panel shows an icon of its own, which a panel's `icons` replaces, named as
 * Filament's icon aliases are.
 *
 * This interface was referenced by `HalogenContractV1Icons`'s JSON-Schema
 * via the `definition` "IconAlias".
 */
export type IconAlias =
    | 'dashboardNavigationItem'
    | 'sidebarGroupCollapseButton'
    | 'topbarOpenDatabaseNotificationsButton'
    | 'themeSwitcherLightButton'
    | 'themeSwitcherDarkButton'
    | 'themeSwitcherSystemButton'
    | 'userMenuLogoutButton'
    | 'tablesSearchField'
    | 'tablesFiltersTriggerButton'
    | 'createAction'
    | 'viewAction'
    | 'editAction'
    | 'deleteAction'
    | 'attachAction'
    | 'detachAction'
    | 'associateAction'
    | 'dissociateAction'
    | 'exportAction'
    | 'importAction'
    | 'restoreAction'
    | 'forceDeleteAction';
/**
 * An element of a drawing: one of SVG's basic shapes, and its geometry and paint attributes by their SVG names. Each attribute overrides lucide's defaults: no fill, a stroke of the text's color 2 wide, round caps and joins.
 *
 * @minItems 2
 *
 * This interface was referenced by `HalogenContractV1Icons`'s JSON-Schema
 * via the `definition` "IconElement".
 */
export type IconElement = [tag: string, attributes: Record<string, string>];
/**
 * An icon's drawing: its SVG elements, in order, in a view box of 24 by 24, in the format of lucide-static's `icon-nodes.json`.
 *
 * @minItems 1
 *
 * This interface was referenced by `HalogenContractV1Icons`'s JSON-Schema
 * via the `definition` "IconNode".
 */
export type IconNode = [IconElement, ...IconElement[]];
/**
 * The lucide release whose icons `LucideIcon` lists. Every lucide package has the same releases, and each renderer pins its framework's at this one.
 *
 * This interface was referenced by `HalogenContractV1Icons`'s JSON-Schema
 * via the `definition` "LucideVersion".
 */
export type LucideVersion = '1.96.0';

/**
 * The icons: lucide's release that the panel draws, a custom icon's name, the drawings that a response carries beside the names, and the places where the panel shows icons of its own.
 */
export interface HalogenContractV1Icons {
    [k: string]: unknown;
}
/**
 * The drawings of the icons that a response names, by icon: a lucide icon's from the `icon-nodes.json` of the release `LucideVersion`'s `lucide-static` package, and a custom icon's from the icon set that draws it. Whatever names icons in a response carries the drawing of each once, beside the names, and none, or an empty object, when it names none. A custom icon that no icon set draws has no drawing here, since the host's asset module draws it.
 *
 * This interface was referenced by `HalogenContractV1Icons`'s JSON-Schema
 * via the `definition` "IconNodes".
 */
export interface IconNodes {
    [k: string]: IconNode;
}
/**
 * The props of the panel's activity log, `Halogen/Activity/Index`: its entries in a table, newest
 * first, which filters them by actor, resource, event and date, leaves out the logins until a filter asks
 * for them, searches them by the record's title or key, and expands each to its changes.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ActivityIndexProps".
 */
export type ActivityIndexProps = SharedProps & {
    /**
     * What the user may do to each entry, which is nothing.
     */
    can: RecordAbilities;
    /**
     * The table's search, sort, filters and page.
     */
    query: TableQuery;
    /**
     * The drawings of the icons that the fields of the entries' changes name.
     */
    recordIconNodes?: IconNodes;
    /**
     * Where each entry's row leads: its record's View page, or nowhere.
     */
    recordUrls: RecordUrls;
    /**
     * The page of entries that the query asks for, each an `ActivityEntry` under `entry` beside the
     * columns' values.
     */
    records: Records;
    /**
     * The log's table, as a resource whose slug is the page's path segment, `activity`.
     */
    resource: Resource;
};
/**
 * What an entry of the activity log records.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ActivityKind".
 */
export type ActivityKind = 'created' | 'updated' | 'deleted' | 'action' | 'bulkAction' | 'security';
/**
 * What acted as the actor of an entry of the activity log.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ActivityOriginKind".
 */
export type ActivityOriginKind = 'mcp' | 'api' | 'assistant' | 'impersonation';
/**
 * What an AI client may do with a resource's records, as an OAuth scope names it: `read` to
 * describe, list, read and search, `write` to create and update, `delete`, and `actions` to run the
 * resource's actions. A scope narrowed to one resource adds its slug, as `read:posts`.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AiScope".
 */
export type AiScope = 'read' | 'write' | 'delete' | 'actions';
/**
 * The props of the confirm page, `Halogen/Auth/ConfirmPassword`, which an action that requires a
 * password confirmation leads to: it asks for the user's password, or for their second factor when
 * they turned one on.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AuthConfirmPasswordProps".
 */
export type AuthConfirmPasswordProps = SharedProps & PasswordConfirmation;
/**
 * The props of the prompt to verify the user's email address, `Halogen/Auth/EmailVerificationPrompt`.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AuthEmailVerificationPromptProps".
 */
export type AuthEmailVerificationPromptProps = SharedProps & {
    /**
     * The address that the verification link goes to.
     */
    email: string;
};
/**
 * The props of the login page, `Halogen/Auth/Login`.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AuthLoginProps".
 */
export type AuthLoginProps = SharedProps & {
    /**
     * The login form: the panel's login page's, its login, password and "Remember me" unless the page
     * sets others. Absent with `url` on a panel without a password login, which shows its other buttons alone.
     */
    form?: Form;
    /**
     * Whether the user's login reached the panel's limit on how long one lasts. Only until the next login.
     */
    hasExpired?: boolean;
    /**
     * The panel's limit in seconds, which logged the user out because they weren't active for as long. Only
     * until the next login.
     */
    idleTimeout?: number;
    /**
     * Where a passkey signs the user in, when the panel offers it: a `GET` answers the WebAuthn request
     * options as JSON, `{"publicKey": ..}`, and a `POST` takes the assertion as `credential` with
     * `remember`.
     */
    passkeyLoginUrl?: string | null;
    /**
     * The sign-up page, when the panel has a registration.
     */
    registrationUrl?: string | null;
    /**
     * The page that asks for a link to reset a forgotten password, when the panel has one.
     */
    requestPasswordResetUrl?: string | null;
    /**
     * The buttons of the providers that the social login offers and the application configured, in
     * order.
     */
    socialProviders?: SocialLoginProvider[];
    /**
     * Where the form posts. Absent without `form`.
     */
    url?: string;
};
/**
 * The props of the second step of a login, `Halogen/Auth/MultiFactorChallenge`, which asks for a
 * code or a passkey once the password passed, or of a session logged in elsewhere that hasn't met
 * the challenge yet.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AuthMultiFactorChallengeProps".
 */
export type AuthMultiFactorChallengeProps = SharedProps & {
    /**
     * Whether the user may answer with one of their recovery codes instead.
     */
    hasRecovery: boolean;
    /**
     * Whether the user is logged in already, as after a login elsewhere in the application, so that
     * the page offers to log out rather than to go back to the login page.
     */
    isLoggedIn: boolean;
    /**
     * The login page, which a user who isn't logged in yet may go back to.
     */
    loginUrl: string;
    /**
     * The options of the passkey ceremony, which the browser passes to `navigator.credentials.get`,
     * when the provider is a passkey.
     */
    passkeyOptions?: unknown;
    /**
     * The provider that the challenge asks for, by its ID.
     */
    provider: string;
    /**
     * The providers that the user turned on, in the panel's order, which the page offers a choice
     * between when there are several.
     */
    providers: MultiFactorChallengeProvider[];
    /**
     * Where "Send a new code" posts, when the provider sends its codes, as email authentication does.
     */
    resendUrl?: string | null;
    /**
     * Where the answer posts, as `{ provider, code }` or `{ recovery_code }`.
     */
    url: string;
};
/**
 * The props of the sign-up page, `Halogen/Auth/Register`.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AuthRegisterProps".
 */
export type AuthRegisterProps = SharedProps & {
    /**
     * The sign-up form: the name, the login, the password and its confirmation, unless the page sets
     * others.
     */
    form: Form;
    /**
     * Where those who have an account log in, which the page links to: the panel's login page, or the
     * panel's own path, where the application's login page takes a guest.
     */
    loginUrl: string;
    /**
     * Where the form posts.
     */
    url: string;
};
/**
 * The props of the page that asks for the email address of the account whose password to reset,
 * `Halogen/Auth/RequestPasswordReset`.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AuthRequestPasswordResetProps".
 */
export type AuthRequestPasswordResetProps = SharedProps & {
    /**
     * The form, which asks for the email address unless the page sets other fields.
     */
    form: Form;
    /**
     * The login page, which the page links back to.
     */
    loginUrl: string;
    /**
     * Where the form posts.
     */
    url: string;
};
/**
 * The props of the page that sets a new password, `Halogen/Auth/ResetPassword`.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AuthResetPasswordProps".
 */
export type AuthResetPasswordProps = SharedProps & {
    /**
     * The email address that the link was sent to, from the link.
     */
    email: string;
    /**
     * The form: the email address, read-only, the new password and its confirmation, unless the page
     * sets other fields.
     */
    form: Form;
    /**
     * Whether the link no longer works: it was used, replaced or is over an hour old.
     */
    isExpired: boolean;
    /**
     * The page that asks for a new link, which an expired link's page offers.
     */
    requestPasswordResetUrl: string;
    /**
     * The token of the link that opened the page.
     */
    token: string;
    /**
     * Where the form posts, with the token.
     */
    url: string;
};
/**
 * The props of the page that a user whom the panel requires multi-factor authentication of sees
 * until they turn a provider on, `Halogen/Auth/SetUpRequiredMultiFactorAuthentication`.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AuthSetUpRequiredMultiFactorAuthenticationProps".
 */
export type AuthSetUpRequiredMultiFactorAuthenticationProps = SharedProps & {
    /**
     * Where "Continue" leads once a provider is on: the page that the user asked for, or else the
     * panel's home. None while the user has no provider on.
     */
    continueUrl?: string | null;
    /**
     * Each provider's state for the user, with its buttons, as the profile shows them.
     */
    multiFactorAuthentication: MultiFactorAuthenticationState;
};
/**
 * The props of a dashboard's page, `Halogen/Dashboard`. The panel's home page without a dashboard sends no `dashboard`,
 * and `guide` or `hiddenResources` where they apply.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "DashboardProps".
 */
export type DashboardProps = SharedProps & {
    /**
     * The badges of the header's actions whose `countBadge` is set, by name, which the page loads after it
     * shows: an action with nothing to show has none. Absent when no action that the user sees has such a
     * badge.
     */
    actionBadges?: {
        [k: string]: NavigationBadge;
    };
    /**
     * What each action in the page's header is for the user, by name: the header hides an action
     * without a state, and shows a disabled one with its tooltip.
     */
    actionStates?: {
        [k: string]: RecordActionState;
    };
    /**
     * A dashboard's breadcrumbs in a cluster: the cluster and the dashboard.
     */
    breadcrumbs?: Breadcrumb[];
    /**
     * The dashboard, with the widgets and header actions that the user may see.
     */
    dashboard?: Dashboard | null;
    /**
     * The errors of the filters' values that their rules refuse, by field.
     */
    filterErrors?: {
        [k: string]: string;
    } | null;
    /**
     * The values of the dashboard's filters that the query string sets, by field.
     */
    filters?: {
        [k: string]: unknown;
    } | null;
    /**
     * The first steps in a panel that registers no resource and no page, beside the profile and a tenant's own. Absent once
     * it registers one, whoever reads the page, and on the page of a dashboard.
     */
    guide?: HomeGuide;
    /**
     * The resources that the menu leaves out because the user may not list their records, only while the application runs
     * in its framework's debug mode. Absent when it leaves out none, when the host builds the menu itself, and on the page
     * of a dashboard.
     */
    hiddenResources?: HiddenResource[];
    /**
     * The labels of the records that the filters' relationship selects hold, by field.
     */
    optionLabels?: OptionLabels | null;
    /**
     * The sub-navigation of the cluster that the dashboard joins: the cluster's members that the
     * user may open.
     */
    subNavigation?: SubNavigationItem[];
    /**
     * The badges of the cluster's sub-navigation, by item URL, which the page loads after it shows:
     * none when no member of the cluster has a badge.
     */
    subNavigationBadges?: {
        [k: string]: NavigationBadge;
    };
    /**
     * This interface was referenced by `undefined`'s JSON-Schema definition
     * via the `patternProperty` "^widget:.+$".
     */
    [k: string]: unknown;
};
/**
 * A computer, or a phone or a tablet.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "DeviceKind".
 */
export type DeviceKind = 'desktop' | 'mobile';
/**
 * Where an answer in a discussion is: every reader sees that one is `running`, and only the user who asked sees that theirs `failed`.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "DiscussionAnswerStatus".
 */
export type DiscussionAnswerStatus = 'running' | 'completed' | 'failed';
/**
 * The props of the page of a visit that failed, `Halogen/Error`.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ErrorProps".
 */
export type ErrorProps = SharedProps & {
    /**
     * What a refused page of a resource asked, for the developer: only on a `403`, and only while the application runs in
     * its framework's debug mode. Absent everywhere else.
     */
    denial?: ErrorDenial;
    /**
     * What the page says in place of its status's words, which the panel writes for the user. Absent where those say enough.
     */
    description?: string;
    /**
     * The failure.
     */
    error: PageError;
    /**
     * The ID of the request, which each line that it wrote to the server's log has and its `X-Request-Id` header holds.
     * Only where the server failed, with a status from `500` on.
     */
    requestId?: string;
};
/**
 * The props of a host's custom page, which keeps the component name it registers: the shared props, its title, its content's width, the header actions that the user may see, the breadcrumbs and sub-navigation of the cluster that it joins, and its own `props`, which its `Props` serializes: an extension point.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "HostPageProps".
 */
export type HostPageProps = SharedProps & {
    /**
     * The page's title.
     */
    title: string;
    /**
     * How wide the content is at most, when the page sets its own width.
     */
    maxContentWidth?: Width | null;
    /**
     * The page's own props, as its `Props` serializes them.
     */
    props: unknown;
    /**
     * The actions in the page's header that the user sees.
     */
    headerActions: ActionItem[];
    /**
     * The badges of the header's actions whose `countBadge` is set, by name, which the page loads after it
     * shows: an action with nothing to show has none. Absent when no action that the user sees has such a
     * badge.
     */
    actionBadges?: {
        [k: string]: NavigationBadge;
    };
    /**
     * What each action in the page's header is for the user, by name: the header hides an action
     * without a state, and shows a disabled one with its tooltip.
     */
    actionStates?: {
        [k: string]: RecordActionState;
    };
    /**
     * The breadcrumbs of a page in a cluster, or of one whose address holds a value: the cluster, the pages at
     * the addresses before each value that the user may open, and the page.
     */
    breadcrumbs?: Breadcrumb[];
    /**
     * The sub-navigation of the cluster that the page joins: the cluster's members that the user
     * may open.
     */
    subNavigation?: SubNavigationItem[];
    /**
     * The badges of the cluster's sub-navigation, by item URL, which the page loads after it shows:
     * none when no member of the cluster has a badge.
     */
    subNavigationBadges?: {
        [k: string]: NavigationBadge;
    };
};
/**
 * The Inertia page object of a page of the panel, by its component: a page that every renderer provides, with its props, or a host's custom page. Inertia's own keys beside `component` and `props`, such as `url` and `version`, are Inertia's protocol, which the contract leaves open. A partial reload's props hold the props it asked for, each as the page's props describe it.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "InertiaPage".
 */
export type InertiaPage =
    | {
          component: 'Halogen/Auth/Login';
          props: AuthLoginProps;
      }
    | {
          component: 'Halogen/Auth/RequestPasswordReset';
          props: AuthRequestPasswordResetProps;
      }
    | {
          component: 'Halogen/Auth/ResetPassword';
          props: AuthResetPasswordProps;
      }
    | {
          component: 'Halogen/Auth/Register';
          props: AuthRegisterProps;
      }
    | {
          component: 'Halogen/Auth/EmailVerificationPrompt';
          props: AuthEmailVerificationPromptProps;
      }
    | {
          component: 'Halogen/Auth/MultiFactorChallenge';
          props: AuthMultiFactorChallengeProps;
      }
    | {
          component: 'Halogen/Auth/SetUpRequiredMultiFactorAuthentication';
          props: AuthSetUpRequiredMultiFactorAuthenticationProps;
      }
    | {
          component: 'Halogen/Auth/ConfirmPassword';
          props: AuthConfirmPasswordProps;
      }
    | {
          component: 'Halogen/Dashboard';
          props: DashboardProps;
      }
    | {
          component: 'Halogen/Error';
          props: ErrorProps;
      }
    | {
          component: 'Halogen/Pages/Show';
          props: PagesShowProps;
      }
    | {
          component: 'Halogen/Resources/Index';
          props: ResourcesIndexProps;
      }
    | {
          component: 'Halogen/Resources/Create';
          props: ResourcesCreateProps;
      }
    | {
          component: 'Halogen/Resources/Edit';
          props: ResourcesEditProps;
      }
    | {
          component: 'Halogen/Resources/View';
          props: ResourcesViewProps;
      }
    | {
          component: 'Halogen/Resources/Related';
          props: ResourcesRelatedProps;
      }
    | {
          component: 'Halogen/Activity/Index';
          props: ActivityIndexProps;
      }
    | {
          component: 'Halogen/OAuth/Authorize';
          props: OauthAuthorizeProps;
      }
    | {
          component: 'Halogen/Screens/Index';
          props: ScreensIndexProps;
      }
    | {
          component: 'Halogen/Screens/Show';
          props: ScreensShowProps;
      }
    | {
          component: string;
          props: HostPageProps;
      };
/**
 * The props of a schema page, `Halogen/Pages/Show`.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "PagesShowProps".
 */
export type PagesShowProps = SharedProps & {
    /**
     * The profile's section that deletes the user's account, when the panel has it.
     */
    accountDeletion?: AccountDeletionState | null;
    /**
     * The badges of the header's actions whose `countBadge` is set, by name, which the page loads after it
     * shows: an action with nothing to show has none. Absent when no action that the user sees has such a
     * badge.
     */
    actionBadges?: {
        [k: string]: NavigationBadge;
    };
    /**
     * The record that the header's actions run on, when a record page shows any. Without it they run on no
     * record, at the page's own URL.
     */
    actionRecord?: ActionRecord;
    /**
     * What each action in the page's header is for the user, by name: the header hides an action
     * without a state, and shows a disabled one with its tooltip.
     */
    actionStates?: {
        [k: string]: RecordActionState;
    };
    /**
     * The user's AI access, which the form's `AiAccess` component shows, when it places one.
     */
    aiAccess?: AiAccessState | null;
    /**
     * A record page's breadcrumbs, its resource's list, its record and the page itself, or a cluster's
     * page's, the cluster and the page.
     */
    breadcrumbs?: Breadcrumb[];
    /**
     * The profile's section of the devices that the user is logged in on. Absent when it has neither a list
     * nor a way to log the others out, on a panel without it, and while the user acts as another.
     */
    devices?: DevicesState | null;
    /**
     * The page's discussion, when it has one.
     */
    discussion?: Discussion | null;
    /**
     * The profile's switch of the discussions' emails, in a panel that sends them and keeps what a user muted.
     */
    discussionMail?: DiscussionMailState | null;
    /**
     * The signed URLs that download the files of the mounted data's `downloadable` fields, under their original names where the field keeps them.
     */
    downloadUrls: FileUrls;
    /**
     * The URLs that the entries link to, by name.
     */
    entryUrls: {
        [k: string]: string;
    };
    /**
     * The files of the mounted data's `openable` fields that the user may open, for the renderer to show over the page. Absent where no field is `openable`.
     */
    fileDetails?: FileDetailsByPath;
    /**
     * The URLs of the files that the mounted data's file fields hold.
     */
    fileUrls: FileUrls;
    /**
     * The widgets below the page's content that the user may see.
     */
    footerWidgets: Widget[];
    /**
     * What each of the form's actions that run on the server is for the user, by name.
     */
    formActions: {
        [k: string]: RecordActionState;
    };
    /**
     * The widgets above the page's content that the user may see.
     */
    headerWidgets: Widget[];
    /**
     * Whether the page is the panel's profile, which the form that changes the user's password
     * follows.
     */
    isProfile: boolean;
    /**
     * The profile's section of the user's multi-factor authentication, when the panel has it.
     */
    multiFactorAuthentication?: MultiFactorAuthenticationState | null;
    /**
     * The labels of the records that the form's relationship selects hold, by field.
     */
    optionLabels?: OptionLabels | null;
    /**
     * The page, with its form as the user may see it and the header actions they may run.
     */
    page: Page;
    /**
     * The data that the page's `mount` gives its form, with only the form's fields and its entries'
     * states, or none when it mounts nothing.
     */
    record?: ResourceRecord | null;
    /**
     * A record page's sub-navigation, the pages of its record that the user may open, or a cluster's
     * page's, the cluster's members that the user may open.
     */
    subNavigation?: SubNavigationItem[];
    /**
     * The badges of the sub-navigation, by item URL, which the page loads after it shows: a record
     * page's are those of the resources nested under its record, and a cluster's page's those of the
     * cluster's members. None when no item has a badge.
     */
    subNavigationBadges?: {
        [k: string]: NavigationBadge;
    };
    /**
     * The page's table, under its form, whose state lives under `table` in the query string: none
     * when the page has no table.
     */
    table?: TableWidgetData | null;
    /**
     * Leaves the form that changes the user's password out of the profile, on a panel without a password login.
     */
    withoutPasswordLogin?: boolean;
    /**
     * This interface was referenced by `undefined`'s JSON-Schema definition
     * via the `patternProperty` "^widget:.+$".
     */
    [k: string]: unknown;
};
/**
 * The props of a resource's list, `Halogen/Resources/Index`.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ResourcesIndexProps".
 */
export type ResourcesIndexProps = SharedProps & {
    /**
     * The badges of the header's and the toolbar's actions whose `countBadge` is set, by name, which the page
     * loads after it shows: an action with nothing to show has none. Absent when no action that the user
     * sees has such a badge.
     */
    actionBadges?: {
        [k: string]: NavigationBadge;
    };
    /**
     * What each action of the header and the table's toolbar that runs on no record is for the
     * user, by name.
     */
    actionStates: {
        [k: string]: RecordActionState;
    };
    /**
     * The summaries of all the records that the list's search, filters and tab match, which load after
     * the page: none for a table without any, for a client-side table, whose records the browser sums
     * up, and for a table over a source whose page holds only some of them.
     */
    allSummaries?: ColumnSummaries | null;
    /**
     * The columns of the table's board, in order, when the query lays the list out as one, whose `records` hold the first ones of each column.
     */
    boardColumns?: BoardColumnRecords[] | null;
    /**
     * The bulk actions that each record of the page allows.
     */
    bulkActions?: BulkActionNames | null;
    /**
     * What the user may do to each record of the page, absent where `records` is.
     */
    can?: RecordAbilities;
    /**
     * Whether the user may create a record.
     */
    canCreate: boolean;
    /**
     * The values of the filters with a form that the query sets, by filter name, with the labels of
     * the records that they choose. A value that the form's rules refuse has none.
     * Absent for a table without such a filter.
     */
    filterForms?: {
        [k: string]: FilterForm;
    };
    /**
     * What the custom filters that the query sets keep, by filter name, as their `indicators`
     * say: none for a filter without them, whose chip shows its label.
     */
    filterIndicators?: {
        [k: string]: FilterIndicator[];
    };
    /**
     * The table's filters with the options that each visit reads again for the user, unlike the
     * kept schema: a relationship filter's related records and a select filter's options that a closure
     * reads. None when the table has neither.
     */
    filters?: Filter[] | null;
    /**
     * The widgets below the table that the user may see.
     */
    footerWidgets: Widget[];
    /**
     * The groups of the page's records, in order, when the query groups them.
     */
    groups?: RecordGroup[] | null;
    /**
     * The header's actions that the user sees, such as the import, which run on no record.
     */
    headerActions: ActionItem[];
    /**
     * The widgets above the table that the user may see, which read its query.
     */
    headerWidgets: Widget[];
    /**
     * What the page shows above its content in place of its title, heading, subheading and last
     * breadcrumb, as the resource sets them.
     */
    heading?: PageHeading;
    /**
     * The values of the table's lazy columns, by the route key of each record and then by column name,
     * which the page asks for as its rows show: those of the page's records, or those of the records
     * whose route keys the query string's `lazy[]` names alone, as a list asks for the rows that it
     * appended or reloaded. `null` for a table without lazy columns.
     */
    lazyStates?: {
        [k: string]: ResourceRecord;
    } | null;
    /**
     * The summaries of the page's records, for the columns that summarize their values: none for a table
     * without any, for a list with one page or one that scrolls on without pages, and for a client-side
     * table, whose records the browser sums up.
     */
    pageSummaries?: ColumnSummaries | null;
    /**
     * The table's search, sort, group, filters, tab and page, absent where `records` is.
     */
    query?: TableQuery;
    /**
     * What each record action is on each record of the page.
     */
    recordActions?: RecordActionStates | null;
    /**
     * The drawings of the icons that the records' cells and record actions name, from the closures of
     * the columns and the actions.
     */
    recordIconNodes?: IconNodes;
    /**
     * What the modal that creates a record of a simple resource, or edits the record that the query
     * string's `edit` names, starts from, which the page asks for as the modal opens.
     */
    recordModal?: RecordModal | null;
    /**
     * Which record each record of the page is under, when the table has a `tree` and the query shows it as
     * one. Null when the records stand in flat rows: a search, a filter, a tab, another sort or more
     * records than the page holds.
     */
    recordParents?: RecordParents | null;
    /**
     * Where the rows that the table's `record_url` gives a URL lead.
     */
    recordUrls?: RecordUrls | null;
    /**
     * The versions of the page's records. Absent where no write needs one, and for a resource that checks no versions.
     */
    recordVersions?: RecordVersions | null;
    /**
     * The page of records that the query asks for, absent from the first response of a list whose
     * table is lazily loaded, which asks for it right after it paints. On a list that scrolls
     * infinitely, a partial reload whose query string's `row` names a record's route key holds that
     * record's row alone, which the browser matches to the row it holds by the route key, as a cell's
     * write asks for it.
     */
    records?: Records;
    /**
     * The resource, as the user may see it. A once prop: a visit from a page that has the same schema leaves it out.
     */
    resource?: Resource;
    /**
     * The views of the list that the user may apply, which the panel's `saved_views` keeps: none
     * for a panel without them and for a table `without_saved_views`.
     */
    savedViews?: SavedViews | null;
    /**
     * Whether the search engine found more records than the list reads of it, so that the search
     * should be refined.
     */
    searchCapped?: boolean;
    /**
     * Whether the resource is simple: the list creates and edits its records in modals, as it has
     * no create or edit pages.
     */
    simple?: boolean;
    /**
     * The sub-navigation of the page: a nested resource's parent record's, whose page the list is,
     * the cluster's that the resource joins, with its members' lenses, or else the list itself and the
     * resource's lenses, when it has any.
     */
    subNavigation?: SubNavigationItem[];
    /**
     * The badges of the sub-navigation, by item URL, which the page loads after it shows: a nested
     * resource's parent record's are those of the resources nested under that record, and the cluster's
     * those of its members. None when no item has a badge.
     */
    subNavigationBadges?: {
        [k: string]: NavigationBadge;
    };
    /**
     * How many records each tab with a badge keeps, by name, which load after the page: none
     * when no tab counts, or when the counting fails.
     */
    tabCounts?: {
        [k: string]: number;
    } | null;
    /**
     * This interface was referenced by `undefined`'s JSON-Schema definition
     * via the `patternProperty` "^widget:.+$".
     */
    [k: string]: unknown;
};
/**
 * The props of a resource's create page, `Halogen/Resources/Create`.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ResourcesCreateProps".
 */
export type ResourcesCreateProps = SharedProps & {
    /**
     * The badges of the header's actions whose `countBadge` is set, by name, which the page loads after it
     * shows: an action with nothing to show has none. Absent when no action that the user sees has such a
     * badge.
     */
    actionBadges?: {
        [k: string]: NavigationBadge;
    };
    /**
     * What each of the header's actions is for the user, by name.
     */
    actionStates: {
        [k: string]: RecordActionState;
    };
    /**
     * What each of the form's actions that run on the server is for the user, by name.
     */
    formActions: {
        [k: string]: RecordActionState;
    };
    /**
     * The header's actions that the user sees, which run on no record.
     */
    headerActions: ActionItem[];
    /**
     * What the page shows above its content in place of its title, heading, subheading and last
     * breadcrumb, as the resource sets them.
     */
    heading?: PageHeading;
    /**
     * The labels of the records that the form's relationship selects start with for the user.
     */
    optionLabels: OptionLabels;
    /**
     * The resource, as the user may see it. A once prop: a visit from a page that has the same schema leaves it out.
     */
    resource?: Resource;
    /**
     * The sub-navigation of the cluster that the resource joins.
     */
    subNavigation?: SubNavigationItem[];
    /**
     * The badges of the cluster's sub-navigation, by item URL, which the page loads after it shows:
     * none when no member of the cluster has a badge.
     */
    subNavigationBadges?: {
        [k: string]: NavigationBadge;
    };
};
/**
 * The props of a record's edit page, `Halogen/Resources/Edit`.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ResourcesEditProps".
 */
export type ResourcesEditProps = SharedProps & {
    /**
     * The badges of the header's actions whose `countBadge` is set, by name, which the page loads after it
     * shows: an action with nothing to show has none. Absent when no action that the user sees has such a
     * badge.
     */
    actionBadges?: {
        [k: string]: NavigationBadge;
    };
    /**
     * What each of the header's actions is on the record, by name.
     */
    actionStates: {
        [k: string]: RecordActionState;
    };
    /**
     * Whether the user may open the record's View page, which its breadcrumb then links to.
     */
    canView: boolean;
    /**
     * The record's discussion, for a user who may read it, when the resource has one.
     */
    discussion?: Discussion | null;
    /**
     * The signed URLs that download the files of the record's `downloadable` fields, under their original names where the field keeps them.
     */
    downloadUrls: FileUrls;
    /**
     * The URLs that the record's entries link to, by name.
     */
    entryUrls: {
        [k: string]: string;
    };
    /**
     * The files of the record's `openable` fields that the user may open, for the renderer to show over the page. Absent where no field is `openable`.
     */
    fileDetails?: FileDetailsByPath;
    /**
     * The URLs of the files that the record's file fields hold.
     */
    fileUrls: FileUrls;
    /**
     * The widgets below the form that the user may see.
     */
    footerWidgets: Widget[];
    /**
     * What each of the form's actions that run on the server is on the record, by name.
     */
    formActions: {
        [k: string]: RecordActionState;
    };
    /**
     * The header's actions that the user sees on the record, by default the built-in View and Delete.
     */
    headerActions: ActionItem[];
    /**
     * The widgets above the form that the user may see, which read the record's key.
     */
    headerWidgets: Widget[];
    /**
     * What the page shows above its content in place of its title, heading, subheading and last
     * breadcrumb, as the resource sets them.
     */
    heading?: PageHeading;
    /**
     * The labels of the records that the record's relationship fields have chosen.
     */
    optionLabels: OptionLabels;
    /**
     * The name of the record's presence channel without its `presence-` prefix, in a panel that
     * broadcasts: the form shows who else has the record open, and the field each of them is in.
     */
    presence?: string | null;
    /**
     * The record, without the fields that the user may not see.
     */
    record: ResourceRecord;
    /**
     * The record's neighbours in the list that the page's `list` query holds, which the page asks for
     * after it shows. `null` for a list that the user can't open. A page without a `list` query has none, as
     * has a resource `withoutRecordNavigation`.
     */
    recordNavigation?: RecordNavigation | null;
    /**
     * The badges of the managers' tabs, by relation, which the page loads after it shows.
     */
    relationManagerBadges?: {
        [k: string]: NavigationBadge;
    } | null;
    /**
     * The tabs of the record's relation managers, under the form.
     */
    relationManagers: RelationManagerTab[];
    /**
     * Whether the managers' tabs follow a first tab of the record's own, in one row.
     */
    relationManagersCombined?: boolean;
    /**
     * The resource, as the user may see it. A once prop: a visit from a page that has the same schema leaves it out.
     */
    resource?: Resource;
    /**
     * The record's sub-navigation, the pages of the record that the user may open, or else the
     * sub-navigation of the cluster that the resource joins.
     */
    subNavigation?: SubNavigationItem[];
    /**
     * The badges of the sub-navigation, by item URL, which the page loads after it shows: the record's
     * are those of the resources nested under it, and the cluster's those of its members. None when no
     * item has a badge.
     */
    subNavigationBadges?: {
        [k: string]: NavigationBadge;
    };
    [k: string]: unknown;
};
/**
 * The props of a record's View page, `Halogen/Resources/View`: the record's
 * infolist with its lazy sections' entries, or else its form read-only with the labels and URLs
 * that the form shows.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ResourcesViewProps".
 */
export type ResourcesViewProps = SharedProps & {
    /**
     * The badges of the header's actions whose `countBadge` is set, by name, which the page loads after it
     * shows: an action with nothing to show has none. Absent when no action that the user sees has such a
     * badge.
     */
    actionBadges?: {
        [k: string]: NavigationBadge;
    };
    /**
     * What each of the header's actions is on the record, by name.
     */
    actionStates: {
        [k: string]: RecordActionState;
    };
    /**
     * The record's timeline, newest first, a page at a time, which the page asks for as its
     * Activity section scrolls into view.
     */
    activity?: ActivityPage | null;
    /**
     * The panel's Activity page filtered by the record, when the user may open it.
     */
    activityUrl?: string | null;
    /**
     * The AI access of the user whom the record is, which the resource's policy's
     * `revoke_ai_access` lets an admin see and revoke here.
     */
    aiAccess?: AiAccessState | null;
    /**
     * Whether the user may view the record, which the previews of its private files require.
     */
    canView: boolean;
    /**
     * The record's discussion, for a user who may read it, when the resource has one.
     */
    discussion?: Discussion | null;
    /**
     * The signed URLs that download the files of the form's `downloadable` fields, under their original names where the field keeps them, which only the form needs.
     */
    downloadUrls?: FileUrls | null;
    /**
     * The URLs that the record's entries link to, by name.
     */
    entryUrls: {
        [k: string]: string;
    };
    /**
     * The files of the form's `openable` fields that the user may open, for the renderer to show over the page. Absent where no field is `openable`.
     */
    fileDetails?: FileDetailsByPath;
    /**
     * The URLs of the files that the form's file fields hold, which only the form needs.
     */
    fileUrls?: FileUrls | null;
    /**
     * The widgets below the record that the user may see.
     */
    footerWidgets: Widget[];
    /**
     * Whether the page shows the record's timeline of the panel's activity log, which the user may
     * see: the resource's policy's `view_activity`, or else its `view`, allows them.
     */
    hasActivity?: boolean;
    /**
     * The header's actions that the user sees on the record, by default the built-in Edit.
     */
    headerActions: ActionItem[];
    /**
     * The widgets above the record that the user may see, which read its key.
     */
    headerWidgets: Widget[];
    /**
     * What the page shows above its content in place of its title, heading, subheading and last
     * breadcrumb, as the resource sets them.
     */
    heading?: PageHeading;
    /**
     * The states of the entries of the infolist's lazy sections that have loaded, by section key.
     */
    lazyEntries?: {
        [k: string]: EntryStates;
    } | null;
    /**
     * The labels of the records that the form's relationship fields have chosen, which only the
     * form needs.
     */
    optionLabels?: OptionLabels | null;
    /**
     * The record, with the states of the entries that the page shows outside lazy sections.
     */
    record: ResourceRecord;
    /**
     * The record's neighbours in the list that the page's `list` query holds, which the page asks for
     * after it shows. `null` for a list that the user can't open. A page without a `list` query has none, as
     * has a resource `withoutRecordNavigation`.
     */
    recordNavigation?: RecordNavigation | null;
    /**
     * The badges of the managers' tabs, by relation, which the page loads after it shows.
     */
    relationManagerBadges?: {
        [k: string]: NavigationBadge;
    } | null;
    /**
     * The tabs of the record's relation managers, which only show the related records here.
     */
    relationManagers: RelationManagerTab[];
    /**
     * Whether the managers' tabs follow a first tab of the record's own, in one row.
     */
    relationManagersCombined?: boolean;
    /**
     * The resource, as the user may see it. A once prop: a visit from a page that has the same schema leaves it out.
     */
    resource?: Resource;
    /**
     * The record's sub-navigation, the pages of the record that the user may open, or else the
     * sub-navigation of the cluster that the resource joins.
     */
    subNavigation?: SubNavigationItem[];
    /**
     * The badges of the sub-navigation, by item URL, which the page loads after it shows: the record's
     * are those of the resources nested under it, and the cluster's those of its members. None when no
     * item has a badge.
     */
    subNavigationBadges?: {
        [k: string]: NavigationBadge;
    };
    [k: string]: unknown;
};
/**
 * The props of a record's page of its related records, `Halogen/Resources/Related`: one relation
 * manager of the record, alone on a page of its own, whose rows' and header's actions run as the
 * manager's do in a tab.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ResourcesRelatedProps".
 */
export type ResourcesRelatedProps = SharedProps & {
    /**
     * The page's breadcrumbs: the owner's list, the owner record and the page itself.
     */
    breadcrumbs: Breadcrumb[];
    /**
     * The owner record's route key and title.
     */
    record: ResourceRecord;
    /**
     * The manager, whose table the prop `relationManager:{name}` holds.
     */
    relation: RelationManagerTab;
    /**
     * The owner record's resource, as the user may see it. A once prop: a visit from a page that has the same schema leaves it out.
     */
    resource?: Resource;
    /**
     * The owner record's sub-navigation: the pages of the record that the user may open.
     */
    subNavigation?: SubNavigationItem[];
    /**
     * The badges of the owner record's sub-navigation, by item URL, which the page loads after it
     * shows: those of the resources nested under the record. None when none of them has a badge.
     */
    subNavigationBadges?: {
        [k: string]: NavigationBadge;
    };
    /**
     * The page's title, the manager's label.
     */
    title: string;
    [k: string]: unknown;
};
/**
 * The props of the consent page, `Halogen/OAuth/Authorize`, where a logged-in user lets a client
 * act as them at one of the panel's servers, its MCP server or its HTTP API: it names the client,
 * the server and where the client sends the user back, lists the scopes it asks for, which the
 * user may untick, and the resources and the tenants that the user may narrow them to, before
 * Allow or Deny.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "OauthAuthorizeProps".
 */
export type OauthAuthorizeProps = SharedProps & {
    /**
     * The client that asks.
     */
    client: OauthClientInfo;
    /**
     * Whether the user let the client in before, at this server or another, so that the page asks
     * only for what the client adds: a step-up.
     */
    isStepUp: boolean;
    /**
     * Where the client sends the user back, exactly as it registered it.
     */
    redirectUri: string;
    /**
     * The pending authorization request that the answer is for, which the server takes once.
     */
    request: string;
    /**
     * The resources that the user may narrow the scopes to, by their slugs, all of them unless the
     * user picks some.
     */
    resources: ConsentResource[];
    /**
     * The scopes that the client asks for, in their order from the least to the most privileged.
     * One that the client holds at any of the panel's servers shows as granted.
     */
    scopes: ConsentScope[];
    /**
     * The resources that the request narrowed its scopes to already, which the page starts with, or
     * none for every resource.
     */
    selectedResources: string[];
    /**
     * The server that the client asks to act at.
     */
    server: OauthServer;
    /**
     * The keys of the tenants that the user limited the client to before, which the page starts
     * with, or none for a client that works wherever the user does.
     */
    selectedTenants?: string[];
    /**
     * The user's tenants, which the client works in all of, and in those that the user joins later,
     * unless the user picks some. None in a panel without tenants.
     */
    tenantOptions?: AiTenantOption[];
    /**
     * Where the answer posts, as `{ request, allow, scopes, resources, tenants }`.
     */
    url: string;
};
/**
 * The props of the page that lists the saved screens, `Halogen/Screens/Index`.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ScreensIndexProps".
 */
export type ScreensIndexProps = SharedProps & {
    /**
     * The user's screens, then those that others share, each in title order.
     */
    screens: SavedScreen[];
};
/**
 * The props of a screen's page, `Halogen/Screens/Show`: a saved one, or one of a conversation that nobody saved.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ScreensShowProps".
 */
export type ScreensShowProps = SharedProps & {
    /**
     * What the panel keeps of it. Absent for a screen of a conversation.
     */
    saved?: SavedScreen;
    /**
     * The call that composed it, which a save names. Absent for a saved one.
     */
    source?: ScreenSource;
    /**
     * The screen, as the viewer sees it.
     */
    view: ScreenView;
};
/**
 * What the user answers a provider's challenge with.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "MultiFactorChallengeInput".
 */
export type MultiFactorChallengeInput =
    | {
          /**
           * How many digits the code has.
           */
          length: number;
          type: 'code';
      }
    | {
          type: 'passkey';
      };
/**
 * The name of the prop that holds a relation manager's table, `relationManager:{relation}`, such
 * as `relationManager:posts`. Each manager's table is a prop of its own, so that a partial reload
 * of one replaces it whole.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "RelationManagerProp".
 */
export type RelationManagerProp = `relationManager:${string}`;
/**
 * The name of the prop that holds a widget's data, `widget:{name}`, such as
 * `widget:posts-overview`. Each widget's data is a prop of its own, which loads apart from the page.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "WidgetProp".
 */
export type WidgetProp = `widget:${string}`;

/**
 * The pages that every renderer provides, by their Inertia component, with their props, the keyed props `widget:{name}` and `relationManager:{relation}`, and a host's custom page.
 */
export interface HalogenContractV1Pages {
    [k: string]: unknown;
}
/**
 * A personal access token as the account page lists it, without its plain text or its hash.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AccessTokenItem".
 */
export interface AccessTokenItem {
    /**
     * When it was created, as an RFC 3339 instant.
     */
    createdAt: string;
    /**
     * When it stops working.
     */
    expiresAt: string;
    /**
     * What the token lets a client do.
     */
    grant: AiGrantSummary;
    /**
     * The token's ID, which Revoke names.
     */
    id: string;
    /**
     * Whether it stopped working already.
     */
    isExpired: boolean;
    /**
     * When it last authenticated a request, to the minute.
     */
    lastUsedAt?: string;
    /**
     * The name its user gave it, such as the client it's for.
     */
    name: string;
}
/**
 * What a credential's grant lets a client do, as a list shows it: its scopes, and the resources
 * they cover.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AiGrantSummary".
 */
export interface AiGrantSummary {
    /**
     * The labels of the resources that the scopes cover, or none for every resource of the panel.
     */
    resources?: string[];
    /**
     * The scopes, `read`, `write`, `delete` and `actions`, from the least to the most privileged.
     */
    scopes: string[];
    /**
     * The names of the tenants that the credential works in, or none for wherever its user works. A
     * tenant that the user left is its key.
     */
    tenants?: string[];
}
/**
 * The profile's section that deletes the user's account, which a recent confirmation of the user's
 * password or second factor comes before.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AccountDeletionState".
 */
export interface AccountDeletionState {
    /**
     * Why the user may not delete their account, which the section shows in place of its button: the
     * policy's reason, or that the user acts as another. Absent when they may.
     */
    denial?: string;
    /**
     * The profile's own URL, where a `DELETE` deletes the account, then logs the user out and leads to
     * the login page.
     */
    url: string;
}
/**
 * The record that the actions of a record page's header run on, at its resource's own URLs.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ActionRecord".
 */
export interface ActionRecord {
    /**
     * The record's route key.
     */
    key: string;
    /**
     * What one record of the resource is called, which Delete's confirmation names.
     */
    modelLabel: string;
    /**
     * The resource's slug, which a nested resource's starts with its parent record's path.
     */
    resource: string;
    /**
     * The record's title.
     */
    title: string;
}
/**
 * A field that an entry changed, as the viewer may see it now, what a relation manager attached and detached, or what an action reported that it changed beyond the record's columns.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ActivityChange".
 */
export interface ActivityChange {
    /**
     * The form's field, which formats both values as the record's View page would.
     */
    component?: Component;
    /**
     * The field's name, the relation manager's prop, as `relationManager:tags`, whose values are the keys that it attached in `new` and those that it detached in `old`, or the name of what an action reported.
     */
    field: string;
    /**
     * What the items of a list of related records hold their record's key under, by the list's path, as `slots.cues`. Two items with one key are the same item before and after the write. A related record that the write left as it was may hold its key alone. A list that a column holds has no entry here.
     */
    itemKeys?: {
        [k: string]: string;
    };
    /**
     * The field's label, the relation manager's title, or the label that the action gave what it reported.
     */
    label: string;
    /**
     * Whether the value is secret: the activity log shows that it changed alone, and a proposal the value that it writes, with `old` null.
     */
    masked?: boolean;
    /**
     * The value after the write, `null` for a delete.
     */
    new: unknown;
    /**
     * The value before the write, `null` for a create.
     */
    old: unknown;
    /**
     * The titles of the records that either value names, by `field` or by the path of a select in a list's items. A record whose title the viewer may not see has none, so its key shows.
     */
    optionLabels?: OptionLabels;
    /**
     * Whether Restore puts the field's old value back for the viewer: the resource is `restorable`, the viewer may write the field, and the log kept its old value, which it keeps of no secret, relationship or file.
     */
    restorable?: boolean;
}
/**
 * An entry of the activity log, as a viewer sees it.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ActivityEntry".
 */
export interface ActivityEntry {
    /**
     * The user who wrote, ran or did it, when the account still exists.
     */
    actor?: PanelUser;
    /**
     * How many records the bulk run of the entry wrote, which share its batch.
     */
    batchSize?: number;
    /**
     * The fields that the write changed and the viewer may see now, in the form's order, then what an action reported that it changed beyond them.
     */
    changes: ActivityChange[];
    /**
     * When it happened, in RFC 3339.
     */
    createdAt: string;
    /**
     * The event: `created`, `updated` or `deleted`, `values_restored` for a restore, `reorder` for a
     * reordering, an action's wire name, `page_saved`, or a security event's, such as `logged_in`.
     */
    event: string;
    /**
     * The entry's ID, a ULID.
     */
    id: string;
    /**
     * What the entry records.
     */
    kind: ActivityKind;
    /**
     * What happened, in the panel's words: "Created", or an action's label.
     */
    label: string;
    /**
     * Where the entry comes from, when it isn't the actor on the panel's own pages: a client, or a
     * user, that acted as them.
     */
    origin?: ActivityOrigin;
    /**
     * The record's key, when the entry has a record.
     */
    recordKey?: string;
    /**
     * The record's View page, when the record still exists and the viewer may view it.
     */
    recordUrl?: string;
    /**
     * The slug of the resource or of the page that the entry happened on, when it has one, a nested resource's under its parent's, as `meetups/agenda-items`: a record's resource, a saved page, or the resource or page whose action ran on no record.
     */
    resource?: string;
    /**
     * Where Restore previews the entry's restorable changes, `GET` with `field` for one of them, and puts their old values back, `POST` with an `ActivityRestoreWrite`: present when the viewer may restore one of them.
     */
    restoreUrl?: string;
    /**
     * The entry whose old values this one put back, while the log keeps it.
     */
    restoredFrom?: ActivityRestoredFrom;
}
/**
 * Where an entry of the activity log comes from, when it isn't the actor on the panel's own pages.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ActivityOrigin".
 */
export interface ActivityOrigin {
    /**
     * The client's name, such as `Claude`, for an MCP or an API client.
     */
    client?: string;
    /**
     * The ID of the conversation in which the user approved the write, for the assistant.
     */
    conversation?: string;
    /**
     * The name of the user who acted as the actor, when the account still exists, for an impersonation.
     */
    impersonator?: string;
    /**
     * What acted as the actor.
     */
    kind: ActivityOriginKind;
}
/**
 * The entry whose old values a restore put back.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ActivityRestoredFrom".
 */
export interface ActivityRestoredFrom {
    /**
     * When it happened, in RFC 3339.
     */
    createdAt: string;
    /**
     * The entry's ID, a ULID.
     */
    id: string;
}
/**
 * A page of a record's timeline, newest first: an infinite scroll prop, whose cursors travel apart
 * from it.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ActivityPage".
 */
export interface ActivityPage {
    /**
     * The page's entries, newest first.
     */
    data: ActivityEntry[];
    /**
     * The drawings of the icons that the changes' fields name. Absent without one.
     */
    iconNodes?: IconNodes;
}
/**
 * What Restore would write on the record as it stands, which `GET {restoreUrl}` answers as a write's preview tells it: each field whose value it changes, with its value now as `old` and the value it puts back as `new`, and the record's version, which the restore sends in `If-Match`.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ActivityRestorePreview".
 */
export interface ActivityRestorePreview {
    /**
     * The fields that the restore changes, in the form's order: none when the record holds their old values already.
     */
    changes: ActivityChange[];
    /**
     * The drawings of the icons that the changes' fields name. Absent without one.
     */
    iconNodes?: IconNodes;
    /**
     * The record's version as the preview read it: none for a resource that checks no versions.
     */
    version?: RecordVersion;
}
/**
 * The JSON body of a restore, `POST {restoreUrl}`: the fields whose old values it puts back. `If-Match` holds the version that its preview read.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ActivityRestoreWrite".
 */
export interface ActivityRestoreWrite {
    /**
     * The fields, as the entry's changes name them, such as `title` or a locale's `summary.vi`.
     *
     * @minItems 1
     */
    fields: [string, ...string[]];
}
/**
 * A user's AI access as one page shows it: their tokens and connected clients, with New token on
 * their own profile, and Revoke wherever the page shows it.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AiAccessState".
 */
export interface AiAccessState {
    /**
     * The AI clients that the user connected, newest first.
     */
    clients: AiClientItem[];
    /**
     * The URL of the user's connected clients, whose Revoke deletes `{clientsUrl}/{id}`. None in a
     * panel without an OAuth server, whose page lists no clients.
     */
    clientsUrl?: string;
    /**
     * Whether the page is the user's own, rather than a user's View page that an admin sees.
     */
    isOwn: boolean;
    /**
     * The panel's MCP server, which a client connects to with a token. None in a panel that serves
     * its HTTP API alone.
     */
    mcpUrl?: string;
    /**
     * What New token offers: none where the page shows another user's access, or the panel keeps
     * no personal access tokens.
     */
    newToken?: NewAccessTokenOptions;
    /**
     * The user's tokens that aren't revoked, newest first, the expired ones included.
     */
    tokens: AccessTokenItem[];
    /**
     * The URL of the user's tokens: New token posts to it, and Revoke deletes `{tokensUrl}/{id}`.
     * None in a panel that keeps no personal access tokens, whose page lists no tokens.
     */
    tokensUrl?: string;
}
/**
 * An AI client that the user connected through OAuth, or that their organization's identity
 * provider granted access, with what it may do at each of the panel's servers. Revoke takes it
 * from all of them.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AiClientItem".
 */
export interface AiClientItem {
    /**
     * When the user, or the identity provider, first granted it access, as an RFC 3339 instant.
     */
    connectedAt: string;
    /**
     * The host that the client's metadata names, such as `claude.ai`.
     */
    host?: string;
    /**
     * The client's ID, which Revoke names.
     */
    id: string;
    /**
     * When it last called the panel.
     */
    lastUsedAt?: string;
    /**
     * The URL of the client's logo.
     */
    logoUrl?: string;
    /**
     * The client's name, from its metadata.
     */
    name: string;
    /**
     * What the client may do at each server that it was let in, the MCP server before the API.
     *
     * @minItems 1
     */
    servers: [AiClientServer, ...AiClientServer[]];
}
/**
 * What an AI client may do at one of the panel's servers: its MCP server or its HTTP API.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AiClientServer".
 */
export interface AiClientServer {
    /**
     * What the client may do there.
     */
    grant: AiGrantSummary;
    /**
     * The identity provider that granted the access, for a connection that the organization
     * manages, or none for the user's own consent.
     */
    issuer?: string;
    /**
     * The server's name, such as `MCP server` or `HTTP API`.
     */
    label: string;
}
/**
 * What New token offers the user: the scopes and resources that they reach, and the lifetimes that
 * the panel allows.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "NewAccessTokenOptions".
 */
export interface NewAccessTokenOptions {
    /**
     * The confirm page, which a user who hasn't confirmed it's them recently passes first.
     */
    confirmUrl: string;
    /**
     * The lifetime that the modal starts on, in days.
     */
    defaultExpiresInDays: number;
    /**
     * The lifetimes that the user picks from, in days, the shortest first. Every token expires.
     */
    expiresInDays: number[];
    /**
     * The resources that the user reaches, which the token covers all of unless the user picks some.
     */
    resources: AiResourceOption[];
    /**
     * The scopes that some resource the user reaches allows, from the least privileged: `read`
     * alone for a user who only reads.
     */
    scopes: string[];
    /**
     * The user's tenants, which the token works in all of, and in those that the user joins later,
     * unless the user picks some. None in a panel without tenants.
     */
    tenants?: AiTenantOption[];
}
/**
 * A resource that a token may be narrowed to.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AiResourceOption".
 */
export interface AiResourceOption {
    /**
     * The resource's label, such as `Posts`.
     */
    label: string;
    /**
     * The resource's slug, which the token's scopes name.
     */
    value: string;
}
/**
 * A tenant of the user's that a credential may be limited to.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AiTenantOption".
 */
export interface AiTenantOption {
    /**
     * The tenant's name, such as `The Forge`.
     */
    label: string;
    /**
     * The tenant's key, which the answer names.
     */
    value: string;
}
/**
 * A new secret for the user's authenticator app, which `GET {panel}/multi-factor-authentication/app/create`
 * answers, and which the set-up shows as a QR code of its URL until a code confirms it.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AppAuthenticationSecret".
 */
export interface AppAuthenticationSecret {
    /**
     * The secret, in base32, which the user may type into the app.
     */
    secret: string;
    /**
     * Its `otpauth://` URL, which the QR code holds.
     */
    url: string;
}
/**
 * The user's app authentication.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "AppAuthenticationState".
 */
export interface AppAuthenticationState {
    /**
     * Whether the user may replace their recovery codes with new ones.
     */
    canRegenerateRecoveryCodes: boolean;
    /**
     * How many digits the app's codes have.
     */
    codeLength: number;
    /**
     * Whether the user set an authenticator app up.
     */
    isEnabled: boolean;
    /**
     * Whether the set-up gives recovery codes.
     */
    isRecoverable: boolean;
    /**
     * How many unused recovery codes the user has.
     */
    recoveryCodesRemaining: number;
}
/**
 * How a user confirms it's them: with their password, or with their second factor when they turned one
 * on. The confirm page has it among its props, and answers it alone to a request that expects JSON and
 * isn't an Inertia visit, which the dialog over an action that asks for a confirmation makes.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "PasswordConfirmation".
 */
export interface PasswordConfirmation {
    /**
     * The page that the user returns to without confirming: the one the action ran from.
     */
    cancelUrl: string;
    /**
     * Whether the user has a password, which the page asks for without a second factor. False for every user
     * of a panel without a password login. With neither, the page offers to log in again, since a recent login
     * then confirms it's them.
     */
    hasPassword: boolean;
    /**
     * Whether the user may answer with one of their recovery codes instead.
     */
    hasRecovery: boolean;
    /**
     * The options of the passkey ceremony, which the browser passes to `navigator.credentials.get`,
     * when the provider is a passkey.
     */
    passkeyOptions?: unknown;
    /**
     * The second factor that the page asks for, by its ID, when the user has one.
     */
    provider?: string | null;
    /**
     * The second factors that the user turned on, in the panel's order, which the page asks for
     * instead of the password, and offers a choice between when there are several. None asks for the
     * password.
     */
    providers: MultiFactorChallengeProvider[];
    /**
     * Where "Send a new code" posts, when the provider sends its codes, as email authentication does. It
     * answers as `url` does, with a `202`.
     */
    resendUrl?: string | null;
    /**
     * Where the answer posts, as `{ password }`, or `{ provider, code }` or `{ recovery_code }` for a
     * second factor. A wrong one's error names the field that it sent. A right one gets a `201` without a
     * body when the request expects JSON and isn't an Inertia visit, and a redirect otherwise.
     */
    url: string;
}
/**
 * A provider of a multi-factor challenge, as the page offers it.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "MultiFactorChallengeProvider".
 */
export interface MultiFactorChallengeProvider {
    /**
     * The provider's ID, which the answer names.
     */
    id: string;
    /**
     * What the user answers it with.
     */
    input: MultiFactorChallengeInput;
    /**
     * What the choice between providers calls it, such as "Authenticator app".
     */
    label: string;
}
/**
 * A provider that the login page offers a button for, as in "Continue with GitHub".
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "SocialLoginProvider".
 */
export interface SocialLoginProvider {
    /**
     * The button's icon.
     */
    icon?: Icon;
    /**
     * The provider's name on its button, such as `GitHub`.
     */
    label: string;
    /**
     * The provider's name, such as `github`.
     */
    name: string;
    /**
     * Where the button leads: the panel's redirect to the provider.
     */
    url: string;
}
/**
 * The user's multi-factor authentication, by provider, which the profile's section and the set-up
 * page show and change. A provider that the panel doesn't offer is left out.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "MultiFactorAuthenticationState".
 */
export interface MultiFactorAuthenticationState {
    /**
     * Codes from an authenticator app.
     */
    app?: AppAuthenticationState;
    /**
     * The confirm page, which a user who hasn't confirmed it's them recently passes before they change
     * a factor.
     */
    confirmUrl: string;
    /**
     * Codes by email.
     */
    email?: EmailAuthenticationState;
    /**
     * Whether the panel requires the user to keep a provider on.
     */
    isRequired: boolean;
    /**
     * The user's passkeys.
     */
    passkeys?: RegisteredPasskey[];
    /**
     * The host's and the plugins' own providers, in the panel's order, each with the actions that
     * manage it for the user.
     */
    providers?: MultiFactorAuthenticationProviderState[];
}
/**
 * The user's email authentication.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "EmailAuthenticationState".
 */
export interface EmailAuthenticationState {
    /**
     * How many digits the mailed codes have.
     */
    codeLength: number;
    /**
     * Whether the user turned codes by email on.
     */
    isEnabled: boolean;
}
/**
 * A passkey that the user registered.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "RegisteredPasskey".
 */
export interface RegisteredPasskey {
    /**
     * When the user registered it, as an RFC 3339 instant.
     */
    createdAt: string;
    /**
     * The credential's ID, which removing it names.
     */
    id: string;
    /**
     * When it last passed a challenge.
     */
    lastUsedAt?: string;
    /**
     * What the user called it.
     */
    name: string;
}
/**
 * A provider of the host's or a plugin's own, such as codes by text message, as the user has it.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "MultiFactorAuthenticationProviderState".
 */
export interface MultiFactorAuthenticationProviderState {
    /**
     * The actions that the user may run on the provider, such as setting it up or turning it off,
     * which `POST {panel}/multi-factor-authentication/{id}/actions/{action}` runs.
     */
    actions?: Action[];
    /**
     * The provider's ID among the panel's providers, which its actions' URLs name.
     */
    id: string;
    /**
     * Whether the user turned the provider on.
     */
    isEnabled: boolean;
    /**
     * The provider's name, as the choice between providers shows it.
     */
    label: string;
}
/**
 * A resource that the consent page offers to narrow the scopes to.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ConsentResource".
 */
export interface ConsentResource {
    /**
     * The resource's plural label, such as `Posts`.
     */
    label: string;
    /**
     * The resource's slug, which a narrowed scope names, as `posts` in `read:posts`.
     */
    slug: string;
}
/**
 * A scope that a client asks for, as the consent page lists it.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ConsentScope".
 */
export interface ConsentScope {
    /**
     * Whether the user granted it to the client before, so that it stays granted.
     */
    isGranted: boolean;
    /**
     * What the scope lets the client do, in the user's language.
     */
    label: string;
    /**
     * The scope.
     */
    scope: AiScope;
}
/**
 * The answer to New token, which alone holds the token's plain text: the response is
 * `Cache-Control: no-store`, and the modal shows it once.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "CreatedAccessToken".
 */
export interface CreatedAccessToken {
    /**
     * The panel's MCP server, which the client connects to with the token. None in a panel that
     * serves its HTTP API alone.
     */
    mcpUrl?: string;
    /**
     * The token, which the client sends as `Authorization: Bearer ..`.
     */
    plainText: string;
    /**
     * The token as the list shows it.
     */
    token: AccessTokenItem;
}
/**
 * The first steps in an empty panel, in the words of the backend's language.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "HomeGuide".
 */
export interface HomeGuide {
    /**
     * The file that holds the rule of who may use the panel, from the application's root.
     */
    accessFile: string;
    /**
     * The command that writes a home dashboard.
     */
    dashboardCommand: string;
    /**
     * The page of the docs that starts from an empty panel.
     */
    docsUrl: string;
    /**
     * Whether the application runs in its local environment. Absent anywhere else.
     */
    isLocal?: boolean;
    /**
     * The command that writes a resource.
     */
    resourceCommand: string;
}
/**
 * A resource whose records the user may not list.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "HiddenResource".
 */
export interface HiddenResource {
    /**
     * Its label in the menu, such as `Products`.
     */
    label: string;
    /**
     * The policy's method to check, as the language writes it, such as `ProductPolicy::view_any`. A rule of the panel may
     * have refused before it. Absent when the policy has no such method, which lets nobody in.
     */
    policyMethod?: string;
}
/**
 * A session that the user is logged in with.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "Device".
 */
export interface Device {
    /**
     * The browser's name, such as `Firefox`, by the rules of `conformance/vectors/user-agents.json`.
     * Absent when they name none.
     */
    browser?: string;
    /**
     * The address of the session's last request.
     */
    ipAddress?: string;
    /**
     * Whether the session is the one that asks.
     */
    isCurrent: boolean;
    /**
     * What the device is. Absent when its user agent doesn't say.
     */
    kind?: DeviceKind;
    /**
     * When the user last opened a page or saved something with it, as an RFC 3339 instant. What a page
     * loads by itself doesn't count.
     */
    lastActiveAt: string;
    /**
     * The operating system's name, such as `Windows`, by the same rules. Absent when they name none.
     */
    system?: string;
}
/**
 * The profile's section of the devices that the user is logged in on.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "DevicesState".
 */
export interface DevicesState {
    /**
     * The devices, this one first and then the last active. At most 50. Absent when the panel can't tell
     * them, such as when the sessions aren't in the database.
     *
     * @maxItems 50
     */
    items?: Device[];
    /**
     * Where a `DELETE` with the user's `password` logs out every device but this one. Absent for a user
     * without a password.
     */
    logoutUrl?: string;
    /**
     * How many devices `items` leaves out.
     */
    more?: number;
}
/**
 * What a record's View and edit pages, and a page with a discussion, tell its Discussion button: where
 * the discussion answers, and the newest message, which a new message changes. In a panel that
 * broadcasts, the prop is live on the context's channel, which carries the IDs of the messages alone.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "Discussion".
 */
export interface Discussion {
    /**
     * Whether the user may post and reply: the policy's `discuss`, which defaults to `view`.
     */
    canPost?: boolean;
    /**
     * The ID of the newest message that the user may read, a ULID, which orders the messages: none
     * before the first message.
     */
    latest?: string;
    /**
     * How often the open sheet asks for new messages, in seconds. A prop that is live needs it only while the panel's socket
     * isn't open.
     */
    pollingInterval?: number;
    /**
     * The discussion's URL: `{panel}/{resource}/{key}/discussion`, or `{panel}/{page}/discussion`.
     */
    url: string;
}
/**
 * What makes a message an answer of the assistant's, whose `author` is the user who asked. The page renders its Markdown from `body` by the assistant's rules, where an image is text and only an address of the panel is a link.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "DiscussionAnswer".
 */
export interface DiscussionAnswer {
    /**
     * What it was made of, once it completed.
     */
    read?: DiscussionAnswerRead;
    status: DiscussionAnswerStatus;
}
/**
 * What the model read for an answer in a discussion, as it was then: a field that is renamed or named later changes no earlier answer.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "DiscussionAnswerRead".
 */
export interface DiscussionAnswerRead {
    /**
     * The labels of the record's fields, in the language of the user who asked.
     */
    fields: string[];
    /**
     * How many messages of the discussion, the question included.
     */
    messages: number;
}
/**
 * The assistant in a discussion, for a reader who may ask it.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "DiscussionAssistant".
 */
export interface DiscussionAssistant {
    /**
     * Whether it answers in the discussion at the moment. It takes the next question once it is done.
     */
    isAnswering?: boolean;
    /**
     * The labels of the record's fields that it reads beside the messages, which every reader of the discussion sees.
     */
    reads: string[];
}
/**
 * The profile's switch of the discussions' emails, which the bell still tells of.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "DiscussionMailState".
 */
export interface DiscussionMailState {
    /**
     * Whether the panel emails the user what its discussions tell them.
     */
    enabled: boolean;
    /**
     * Where a `PUT` of `DiscussionMailWrite` turns the emails on or off.
     */
    url: string;
}
/**
 * The JSON body that `PUT {profile}/discussion-mail` takes.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "DiscussionMailWrite".
 */
export interface DiscussionMailWrite {
    enabled: boolean;
}
/**
 * A message of a discussion, as a reader sees it.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "DiscussionMessage".
 */
export interface DiscussionMessage {
    /**
     * On an answer of the assistant's alone.
     */
    answer?: DiscussionAnswer;
    /**
     * Who wrote it, or who asked for an answer of the assistant's: none once their account is gone.
     */
    author?: DiscussionUser;
    /**
     * The Markdown as written, which only a reader who may edit the message receives, for its editor. Every reader receives that of an answer.
     */
    body?: string;
    /**
     * The Markdown rendered on the server and sanitized with the rich editor's allow-list, without raw
     * HTML: empty once the message is deleted, and for an answer.
     */
    bodyHtml: string;
    /**
     * Whether the reader may delete it: its author, or a moderator. For a running answer, that stops it.
     */
    canDelete?: boolean;
    /**
     * Whether the reader may edit it: its author. Nobody edits an answer.
     */
    canEdit?: boolean;
    /**
     * When it was posted, in RFC 3339.
     */
    createdAt: string;
    /**
     * Whether it was deleted, which leaves its place among its replies.
     */
    deleted?: boolean;
    /**
     * When its author last edited it, in RFC 3339.
     */
    editedAt?: string;
    /**
     * The message's ID, a ULID.
     */
    id: string;
    /**
     * Whether the reader muted the thread that the message starts, with `POST {context}/discussion/{message}/mute`, which a `DELETE` takes back. Absent on a reply, and where the panel keeps no mutes.
     */
    isMuted?: boolean;
    /**
     * Whether the reader wrote it, or asked for the answer.
     */
    isOwn?: boolean;
    /**
     * The message that this one replies to, which is never a reply itself.
     */
    parentId?: string;
}
/**
 * A user as a discussion shows them, its messages' authors and the people that the mention picker
 * offers: what the panel shows of them, never their email address.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "DiscussionUser".
 */
export interface DiscussionUser {
    /**
     * The URL of the user's avatar, when they have one.
     */
    avatarUrl?: string;
    /**
     * The ID that the session stores.
     */
    id: RecordKey;
    /**
     * The user's name.
     */
    name: string;
}
/**
 * The JSON body of a message, `POST {record}/discussion`, or of its edit, `PATCH {record}/discussion/{message}`, which keeps the message's place in its thread and sends no `parentId`.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "DiscussionMessageWrite".
 */
export interface DiscussionMessageWrite {
    /**
     * Whether the message asks the assistant, which answers in its thread. A new message alone asks.
     */
    asksAssistant?: boolean;
    /**
     * The message, as Markdown.
     */
    body: string;
    /**
     * The keys of the users whom the message mentions.
     */
    mentions: RecordKey[];
    /**
     * The ID of the message that it replies to, or none for a message of its own.
     */
    parentId?: string | null;
}
/**
 * A page of a discussion, which `GET {context}/discussion` answers: its messages, oldest first, up to
 * the newest, or up to the message before which the request asked.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "DiscussionThread".
 */
export interface DiscussionThread {
    /**
     * What the assistant would read: none for a reader who may not ask it, and where the resource names no fields for it.
     */
    assistant?: DiscussionAssistant;
    /**
     * The cursor of the page of older messages, the ID of the oldest of this one: none when there are
     * no older messages.
     */
    before?: string;
    /**
     * Whether the reader may post and reply.
     */
    canPost?: boolean;
    /**
     * The page's messages, oldest first.
     */
    messages: DiscussionMessage[];
    /**
     * How many messages of the others, the assistant's answers among them, came after the one that the request said the reader saw last.
     */
    unread: number;
}
/**
 * What a refused page of a resource asked of the policy.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "ErrorDenial".
 */
export interface ErrorDenial {
    /**
     * What the user may not open, such as `Products`. Absent unless the page is the resource's list, and so all of it.
     */
    label?: string;
    /**
     * The policy's method to check, as the language writes it, such as `ProductPolicy::view_any`. A rule of the panel may
     * have refused before it. Absent when the policy has no such method, which lets nobody in.
     */
    policyMethod?: string;
}
/**
 * Why a visit failed, as the error page tells it.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "PageError".
 */
export interface PageError {
    /**
     * The error's message, which a `402`, a `403` and a `410` show, since the policy or the panel writes it for
     * the user.
     */
    message: string;
    /**
     * The response's status, such as `404`.
     */
    status: number;
}
/**
 * A record that a global search found: what the resource chose to show of it, and never the record
 * itself.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "GlobalSearchResult".
 */
export interface GlobalSearchResult {
    /**
     * The links beside the result.
     */
    actions?: GlobalSearchResultAction[];
    /**
     * The lines under the title, in order, as "Author: Ann".
     */
    details?: GlobalSearchResultDetail[];
    /**
     * The record's title.
     */
    title: string;
    /**
     * The page the result opens: the record's View or Edit page, or the resource's own URL for it.
     */
    url: string;
}
/**
 * A link beside a global search result, from a URL action of the resource.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "GlobalSearchResultAction".
 */
export interface GlobalSearchResultAction {
    /**
     * The link's text.
     */
    label: string;
    /**
     * The action's name, unique among the result's actions.
     */
    name: string;
    /**
     * Whether it opens in a new tab.
     */
    openUrlInNewTab?: boolean;
    /**
     * The URL it opens, relative or of a scheme that the panel links to.
     */
    url: string;
}
/**
 * A line under a global search result's title.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "GlobalSearchResultDetail".
 */
export interface GlobalSearchResultDetail {
    /**
     * What the value is, as "Author".
     */
    label: string;
    /**
     * The value.
     */
    value: string;
}
/**
 * The results of one place that a global search looked in: the records of a resource, under its
 * navigation label, or the results of a global search provider, under its label. A group names the
 * one or the other.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "GlobalSearchResultGroup".
 */
export interface GlobalSearchResultGroup {
    /**
     * The URL of the resource's list with the same search, on a tab and with filters that hide none of its records.
     * Absent when `results` has every match, and for a list that searches other columns or in another way.
     */
    allResultsUrl?: string;
    /**
     * The resource's navigation label, as its sidebar item names it, as "Blog Posts", or the
     * provider's label.
     */
    label: string;
    /**
     * The provider's ID, for the results of a global search provider of the host or a plugin.
     */
    provider?: string;
    /**
     * The resource's slug, for the records of a resource.
     */
    resource?: string;
    /**
     * The results, in the order the resource's query or the provider returned them.
     */
    results: GlobalSearchResult[];
}
/**
 * A relation manager's tab under a record's edit and View pages, which their `relationManagers`
 * prop lists.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "RelationManagerTab".
 */
export interface RelationManagerTab {
    /**
     * The icon before the tab's text.
     */
    icon?: Icon;
    /**
     * The tab's text.
     */
    label: string;
    /**
     * A group's managers, one under the other in its tab.
     */
    managers?: RelationManagerTab[];
    /**
     * The relation's name, which is also the tab's key.
     */
    name: string;
}
/**
 * A relation manager's table, the page's prop `relationManager:{relation}`: the manager's
 * schema, with the header actions that the user may run, and a page of the owner's related
 * records, with what the user may do to each.
 *
 * This interface was referenced by `undefined`'s JSON-Schema definition
 * via the `patternProperty` "^relationManager:.+$".
 *
 * This interface was referenced by `undefined`'s JSON-Schema definition
 * via the `patternProperty` "^relationManager:.+$".
 *
 * This interface was referenced by `undefined`'s JSON-Schema definition
 * via the `patternProperty` "^relationManager:.+$".
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "RelationManagerTable".
 *
 * This interface was referenced by `RelationManagerTables`'s JSON-Schema definition
 * via the `patternProperty` "^relationManager:.+$".
 */
export interface RelationManagerTable {
    /**
     * The toolbar actions that each record of the page allows, which make it selectable.
     */
    bulkActions: BulkActionNames;
    /**
     * What the user may do to each record of the page.
     */
    can: RecordAbilities;
    /**
     * The values of the filters with a form that the query sets, by filter name, with the labels of
     * the records that they choose. A value that the form's rules refuse has none.
     * Absent for a table without such a filter.
     */
    filterForms?: {
        [k: string]: FilterForm;
    };
    /**
     * What the custom filters that the query sets keep, by filter name, as their `indicators`
     * say: none for a filter without them, whose chip shows its label. Absent when no filter has any.
     */
    filterIndicators?: {
        [k: string]: FilterIndicator[];
    };
    /**
     * The groups of the page's records, in order, when the query groups them.
     */
    groups?: RecordGroup[];
    /**
     * What each of the header's actions that run on the owner is for the user, by name, at the owner's own
     * URLs. An action without a state is the manager's own. Absent when the header shows none.
     */
    headerActionStates?: {
        [k: string]: RecordActionState;
    };
    /**
     * The labels of the records that the create modal's relationship selects start with.
     */
    optionLabels: OptionLabels;
    /**
     * The table's search, sort, group, filters, tab and page.
     */
    query: TableQuery;
    /**
     * What each record action is on each record of the page.
     */
    recordActions: RecordActionStates;
    /**
     * The drawings of the icons that the records' cells and record actions name, from the closures of
     * the columns and the actions.
     */
    recordIconNodes?: IconNodes;
    /**
     * Where the table's `record_url` leads the rows. Absent for a table without one, whose rows open the
     * Edit action that they allow, else their View action, over the page, and lead nowhere without either.
     */
    recordUrls?: RecordUrls;
    /**
     * The versions of the page's records. Absent where no write needs one, and for a resource that checks no versions.
     */
    recordVersions?: RecordVersions;
    /**
     * The page of related records that the manager's query asks for.
     */
    records: Records;
    /**
     * The manager's schema, as the user may see it.
     */
    resource: Resource;
    /**
     * The summaries of the columns that summarize their values, when any does.
     */
    summaries?: TableSummaries;
}
/**
 * The client that asks for a user's consent, from its metadata document or its registration.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "OauthClientInfo".
 */
export interface OauthClientInfo {
    /**
     * The client's home page, when its metadata names one.
     */
    clientUri?: string;
    /**
     * The host of the client's ID, or of its redirect URI for a registered client, such as
     * `claude.ai`, which the user checks the name against.
     */
    host: string;
    /**
     * The client's logo, when its metadata names one.
     */
    logoUri?: string;
    /**
     * The client's name, such as `Claude`.
     */
    name: string;
}
/**
 * A server of the panel that a client asks to act at.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "OauthServer".
 */
export interface OauthServer {
    /**
     * Its name, such as `HTTP API` or `MCP server of The Forge`.
     */
    label: string;
    /**
     * Its URL, which the token is bound to (RFC 8707).
     */
    url: string;
}
/**
 * How long the user stays logged in, from `GET {path}/idle` on a panel with an `idleTimeout` or a
 * `loginSecondsLeft`. Asking isn't an activity.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "IdleStatus".
 */
export interface IdleStatus {
    /**
     * The whole seconds until the login ends, whatever the user does. Absent on a panel without such a limit.
     */
    loginSecondsLeft?: number;
    /**
     * The whole seconds until the login ends if the user does nothing. Absent on a panel without an
     * `idleTimeout`.
     */
    secondsLeft?: number;
}
/**
 * Whether the user confirmed it's them within the panel's timeout, from
 * `GET {passwordConfirmationUrl}/status`. The renderer asks before it runs an action that requires it.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "PasswordConfirmationStatus".
 */
export interface PasswordConfirmationStatus {
    /**
     * Whether an action that requires a confirmation runs without another.
     */
    confirmed: boolean;
}
/**
 * What a cell or an entry of a relationship shows of its related record in a card, `GET {resource}/{key}/peek`, under the policy's `view`: the infolist of the record's View page with the entries that `entries[]` names, in their order, or else with every entry outside a lazy section.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "RecordPeek".
 */
export interface RecordPeek {
    /**
     * The drawings of the icons that the infolist names. Absent without one.
     */
    iconNodes?: IconNodes;
    /**
     * The entries, as the user may see them on the record, without an action.
     */
    infolist: Infolist;
    /**
     * What the entries show.
     */
    states: EntryStates;
}
/**
 * What a record's View page shows of it in a modal, `GET {resource}/{key}/record-view`, which a `ViewAction` that opens in one and a row that previews its record read, under the policy's `view`: the record's infolist with every lazy section's entries, or else its form read-only with the labels and URLs that the form shows. The View of a relation manager's row, `GET {owner}/{key}/relations/{relation}/{related}?operation=view`, reads it too where the related resource has an infolist or the manager has no form, and else the manager's form's `record` and `optionLabels`.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "RecordView".
 */
export interface RecordView {
    /**
     * The signed URLs that download the files of the form's `downloadable` fields, under their original names where the field keeps them, which only the form needs.
     */
    downloadUrls?: FileUrls;
    /**
     * The URLs that the record's entries link to, by name.
     */
    entryUrls: {
        [k: string]: string;
    };
    /**
     * The files of the form's `openable` fields that the user may open, for the renderer to show over the page. Absent where no field is `openable`.
     */
    fileDetails?: FileDetailsByPath;
    /**
     * The URLs of the files that the form's file fields hold, which only the form needs.
     */
    fileUrls?: FileUrls;
    /**
     * The states of the entries of the infolist's lazy sections, by section key.
     */
    lazyEntries?: {
        [k: string]: EntryStates;
    };
    /**
     * The labels of the records that the form's relationship fields have chosen, which only the form needs.
     */
    optionLabels?: OptionLabels;
    /**
     * The record, with the states of the entries that the infolist shows outside lazy sections.
     */
    record: ResourceRecord;
    /**
     * The resource, as the user may see it on the record.
     */
    resource: Resource;
}
/**
 * The tables of a record's relation managers, each under its prop, `relationManager:{relation}`, which loads with the page when the manager is eager or its tab is open, and otherwise when its tab shows.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "RelationManagerTables".
 */
export interface RelationManagerTables {
    [k: string]: RelationManagerTable;
}
/**
 * The data of a page's widgets, each under its prop, `widget:{name}`, which loads apart from the page. Each widget's data is its kind's own, or a `WidgetFailure`.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "WidgetData".
 */
export interface WidgetData {
    /**
     * This interface was referenced by `WidgetData`'s JSON-Schema definition
     * via the `patternProperty` "^widget:.+$".
     */
    [k: string]: unknown;
}
/**
 * What the prop of a widget holds in place of its data where that failed, for the developer: only while the application
 * runs in its framework's debug mode. Everywhere else, Inertia's `rescuedProps` names the prop and no error is sent.
 *
 * This interface was referenced by `HalogenContractV1Pages`'s JSON-Schema
 * via the `definition` "WidgetFailure".
 */
export interface WidgetFailure {
    /**
     * The error's message.
     */
    widgetError: string;
}
/**
 * A table's page of records: numbered with a total, numbered without one, or by cursor.
 *
 * This interface was referenced by `HalogenContractV1Paginator`'s JSON-Schema
 * via the `definition` "Records".
 */
export type Records = Paginator | SimplePaginator | CursorPaginator;

/**
 * Laravel's paginators carry a table's records or a relationship select's options.
 */
export interface HalogenContractV1Paginator {
    [k: string]: unknown;
}
/**
 * A page of records with cursors for the previous and next pages.
 *
 * This interface was referenced by `HalogenContractV1Paginator`'s JSON-Schema
 * via the `definition` "CursorPaginator".
 */
export interface CursorPaginator {
    /**
     * The page's records.
     */
    data: ResourceRecord[];
    path: string;
    per_page: number;
    next_cursor: string | null;
    next_page_url: string | null;
    prev_cursor: string | null;
    prev_page_url: string | null;
}
/**
 * A numbered page of records with the total number of matches.
 *
 * This interface was referenced by `HalogenContractV1Paginator`'s JSON-Schema
 * via the `definition` "Paginator".
 */
export interface Paginator {
    current_page: number;
    /**
     * The page's records.
     */
    data: ResourceRecord[];
    first_page_url: string;
    /**
     * The position of the page's first item, `null` on an empty page.
     */
    from: number | null;
    last_page: number;
    last_page_url: string;
    links: PaginatorLink[];
    next_page_url: string | null;
    path: string;
    per_page: number;
    prev_page_url: string | null;
    /**
     * The position of the page's last item, `null` on an empty page.
     */
    to: number | null;
    total: number;
}
/**
 * An entry of a numbered paginator's `links`: the previous page, a page or the next page, with its `page`, or a gap between two runs of pages, labelled `...`, with no `page`.
 *
 * This interface was referenced by `HalogenContractV1Paginator`'s JSON-Schema
 * via the `definition` "PaginatorLink".
 */
export interface PaginatorLink {
    /**
     * The page's URL, `null` for a gap and for a previous or next page that doesn't exist.
     */
    url: string | null;
    /**
     * The link's text: the page's number, `...` for a gap, or the previous and next pages' words.
     */
    label: string;
    /**
     * The page's number, `null` for a previous or next page that doesn't exist. A gap has none.
     */
    page?: number | null;
    /**
     * Whether it is the current page.
     */
    active: boolean;
}
/**
 * A numbered page without a total. Pages with relative links can omit `path`, `first_page_url` and `current_page_url`.
 *
 * This interface was referenced by `HalogenContractV1Paginator`'s JSON-Schema
 * via the `definition` "SimplePaginator".
 */
export interface SimplePaginator {
    current_page: number;
    /**
     * The paginator's own URL, which a page that Halogen builds leaves out.
     */
    current_page_url?: string;
    /**
     * The page's records.
     */
    data: ResourceRecord[];
    /**
     * The paginator's own URL, which a page that Halogen builds leaves out.
     */
    first_page_url?: string;
    from: number | null;
    next_page_url: string | null;
    /**
     * The paginator's own URL, which a page that Halogen builds leaves out.
     */
    path?: string;
    per_page: number;
    prev_page_url: string | null;
    to: number | null;
}
/**
 * A numbered page of relationship options from the field-options endpoint for `?page=`. The select limits the page size. The total counts all matches.
 *
 * This interface was referenced by `HalogenContractV1Paginator`'s JSON-Schema
 * via the `definition` "SelectOptionPaginator".
 */
export interface SelectOptionPaginator {
    current_page: number;
    /**
     * The page's options.
     */
    data: SelectOption[];
    first_page_url: string;
    /**
     * The position of the page's first item, `null` on an empty page.
     */
    from: number | null;
    last_page: number;
    last_page_url: string;
    links: PaginatorLink[];
    next_page_url: string | null;
    path: string;
    per_page: number;
    prev_page_url: string | null;
    /**
     * The position of the page's last item, `null` on an empty page.
     */
    to: number | null;
    total: number;
}
/**
 * What a calendar shows around its date.
 *
 * This interface was referenced by `HalogenContractV1Query`'s JSON-Schema
 * via the `definition` "CalendarView".
 */
export type CalendarView = 'month' | 'week' | 'day' | 'agenda';
/**
 * A filter's value in the query string, in one of three forms: one value, `filter[name]=v`; a list, `filter[name][]=a&filter[name][]=b`; or fields by key, `filter[name][field]=v`, which a filter's form sends, nested at most sixteen deep. A filter takes at most 1000 values.
 *
 * This interface was referenced by `HalogenContractV1Query`'s JSON-Schema
 * via the `definition` "FilterParam".
 */
export type FilterParam =
    | string
    | string[]
    | {
          [k: string]: FilterParam;
      };
/**
 * A filter's value in the query string: one for `filter[name]`, a list for a repeated
 * `filter[name][]`, or the values of a filter's fields, keyed, for `filter[name][field]`, as a
 * custom filter's form and a query builder's rules send them.
 *
 * This interface was referenced by `HalogenContractV1Query`'s JSON-Schema
 * via the `definition` "FilterValue".
 */
export type FilterValue =
    | string
    | string[]
    | {
          [k: string]: FilterValue;
      };
/**
 * The group that keeps the records together before the sort: its name, or `-name` for the groups from the highest value down. An empty value clears the table's default group.
 *
 * This interface was referenced by `HalogenContractV1Query`'s JSON-Schema
 * via the `definition` "GroupParam".
 */
export type GroupParam = string;
/**
 * A layout of a list's records in place of its rows.
 *
 * This interface was referenced by `HalogenContractV1Query`'s JSON-Schema
 * via the `definition` "ListLayout".
 */
export type ListLayout = 'board' | 'calendar';
/**
 * A rule of a query builder, `filter[builder][i]`: a constraint's operator over its value, where an operator's name that ends in `.inverse` keeps the records the operator doesn't; or an "or" block, whose groups are rules of their own, joined by "and". A builder takes at most 100 rules, nested at most five deep.
 *
 * This interface was referenced by `HalogenContractV1Query`'s JSON-Schema
 * via the `definition` "QueryBuilderRule".
 */
export type QueryBuilderRule =
    | {
          /**
           * The constraint's name.
           */
          constraint: string;
          /**
           * The operator's name, such as `ends_with`, or `contains.inverse`.
           */
          operator: string;
          /**
           * The operator's value: one, a list, or fields such as a range's ends.
           */
          value?:
              | string
              | string[]
              | {
                    [k: string]: string;
                };
      }
    | {
          or: QueryBuilderRule[][];
      };
/**
 * The levels of a sort, in turn, joined by commas, each a column's name, or `-name` from the highest value down: `-published_at,title`. The server reads the first five.
 *
 * This interface was referenced by `HalogenContractV1Query`'s JSON-Schema
 * via the `definition` "SortParam".
 */
export type SortParam = string;
/**
 * How much room a table's rows take.
 *
 * This interface was referenced by `HalogenContractV1Query`'s JSON-Schema
 * via the `definition` "TableDensity".
 */
export type TableDensity = 'compact' | 'comfortable';

/**
 * A table's state in its query string, as the brackets read it, and its query as the page's props carry it, with the saved views that keep it.
 */
export interface HalogenContractV1Query {
    [k: string]: unknown;
}
/**
 * A list's state saved under a name, which its owner applies, renames, updates, shares or
 * deletes, and others apply or copy once it is shared.
 *
 * This interface was referenced by `HalogenContractV1Query`'s JSON-Schema
 * via the `definition` "SavedView".
 */
export interface SavedView {
    /**
     * The view's key, a ULID.
     */
    id: string;
    /**
     * Whether a visit to the list without a query applies the view, for its owner.
     */
    isDefault: boolean;
    /**
     * Whether the view is the user's own, which only they change.
     */
    isOwn: boolean;
    /**
     * The view's name.
     */
    name: string;
    /**
     * Whether the team sees the view.
     */
    shared: boolean;
    /**
     * What the view applies, through the table's whitelist as it stands.
     */
    state: TableState;
}
/**
 * The state of a list that a saved view keeps: its query and the layout of its columns.
 *
 * This interface was referenced by `HalogenContractV1Query`'s JSON-Schema
 * via the `definition` "TableState".
 */
export interface TableState {
    /**
     * How the view lays the table's columns out, or none to leave the viewer's layout as it is.
     */
    layout: TableLayout | null;
    /**
     * The list's query string without its `?`, as its URL holds it: the search, the filters, the
     * sort, the group, the tab and the page size, without the page.
     */
    query: string;
}
/**
 * How a viewer lays a table out: which columns show, in which order, which stay pinned at the
 * start while the rest scroll, how wide the columns they resized are, in pixels, and how dense
 * the rows are. The browser keeps it per user, panel and resource, and a saved view keeps it with
 * its query. It names the table's columns only.
 *
 * This interface was referenced by `HalogenContractV1Query`'s JSON-Schema
 * via the `definition` "TableLayout".
 */
export interface TableLayout {
    /**
     * The columns in the viewer's order, which the others follow in the table's.
     */
    columnOrder: string[];
    /**
     * The width of each column that the viewer resized, in pixels, by column name.
     */
    columnSizing: {
        [k: string]: number;
    };
    /**
     * Whether each toggleable column shows, by column name.
     */
    columnVisibility: {
        [k: string]: boolean;
    };
    /**
     * How much room the rows take.
     */
    density: TableDensity;
    /**
     * The columns pinned at the start, in order.
     */
    pinned: string[];
}
/**
 * A view that the command palette opens, of any list that the user may open.
 * `GET {panel}/saved-views` answers them all: the user's own, then those that others share, each in
 * name order. A list under one record, such as a relation manager's, has none here.
 *
 * This interface was referenced by `HalogenContractV1Query`'s JSON-Schema
 * via the `definition` "SavedViewLink".
 */
export interface SavedViewLink {
    /**
     * The view's key, a ULID.
     */
    id: string;
    /**
     * Whether the view is the user's own.
     */
    isOwn: boolean;
    /**
     * What the menu calls the list.
     */
    listLabel: string;
    /**
     * The path of the list, without a query.
     */
    listUrl: string;
    /**
     * The view's name.
     */
    name: string;
    /**
     * What the view applies, through the table's whitelist as it stands.
     */
    state: TableState;
}
/**
 * The JSON body that saves a list's state as a view, `POST {resource}/saved-views`, which needs a `name`, or changes one of the user's views, `PATCH {resource}/saved-views/{id}`, which keeps what it leaves out. Sharing a view takes the policy's `share_views`.
 *
 * This interface was referenced by `HalogenContractV1Query`'s JSON-Schema
 * via the `definition` "SavedViewWrite".
 */
export interface SavedViewWrite {
    /**
     * Whether a visit to the list without a query applies the view.
     */
    isDefault?: boolean;
    /**
     * The layout of the list's columns, or none to leave the viewer's as it is.
     */
    layout?: TableLayout | null;
    /**
     * The view's name.
     */
    name?: string;
    /**
     * The list's query string, without its `?`, or none for the list's defaults.
     */
    query?: string | null;
    /**
     * Whether the team sees the view.
     */
    shared?: boolean;
}
/**
 * The views of a list that a user may apply: their own, then those that others share with the
 * team, each in name order.
 *
 * This interface was referenced by `HalogenContractV1Query`'s JSON-Schema
 * via the `definition` "SavedViews".
 */
export interface SavedViews {
    /**
     * Whether the resource's policy lets the user share their views with the team.
     */
    canShare: boolean;
    /**
     * The views.
     */
    views: SavedView[];
}
/**
 * A level of a table's sort, or its group, and its direction: `name` in the query string, or
 * `-name` from the highest value down.
 *
 * This interface was referenced by `HalogenContractV1Query`'s JSON-Schema
 * via the `definition` "SortLevel".
 */
export interface SortLevel {
    /**
     * Whether it runs from the highest value down.
     */
    descending: boolean;
    /**
     * The column or the group.
     */
    name: string;
}
/**
 * A table's search, sort, group, filters, tab and page, as its query string sets them.
 *
 * This interface was referenced by `HalogenContractV1Query`'s JSON-Schema
 * via the `definition` "TableQuery".
 */
export interface TableQuery {
    /**
     * What the calendar shows, `?calendar=week`, or else its default view. The other layouts have none.
     */
    calendar?: CalendarView;
    /**
     * The page of a cursor-paginated table, `?cursor=..`.
     */
    cursor: string | null;
    /**
     * The date that the calendar shows, `?date=2026-12-24`, or else today in the panel's time zone. The other layouts have none.
     */
    date?: string;
    /**
     * The filters' values, by filter name.
     */
    filters: {
        [k: string]: FilterValue;
    };
    /**
     * The group that keeps the records together, which orders them before the sort, `?group=stage`
     * or `?group=-stage` for the groups from the highest value down.
     */
    group: SortLevel | null;
    /**
     * The layout in place of the rows, `?layout=board` or `?layout=calendar`, which the table must offer.
     */
    layout?: ListLayout;
    /**
     * How many records each column of the board shows, by its value, `?limits[draft]=50`: one page of the
     * table's page size for a column without one. The column of the records without a value has the empty
     * key.
     */
    limits?: {
        [k: string]: number;
    };
    /**
     * The content locale that the table's translatable columns show, `?locale=..`: one of the
     * table's `locales`, or else their `active`. A table without translatable columns has none.
     */
    locale?: string;
    /**
     * The page that the query string asks for, `?page=..`, or `null` when it asks for none: the paginator holds the one shown.
     */
    page: number | null;
    /**
     * The page size that the query string asks for, `?per_page=..`, or the table's default for one that it doesn't offer; `null` when it asks for none, unless a table widget sets its own.
     */
    perPage: number | null;
    /**
     * The search, `?search=..`.
     */
    search: string | null;
    /**
     * The searches of the columns that search on their own, by column name,
     * `?search_columns[email]=..`.
     */
    searchColumns: {
        [k: string]: string;
    };
    /**
     * The columns to sort by, in turn, `?sort=-published_at,title`: each later one orders the
     * records that the ones before it order alike.
     */
    sort: SortLevel[];
    /**
     * The open tab, `?tab=..`: one of the table's tabs, or else its default tab or its first; `null`
     * for a table without tabs.
     */
    tab: string | null;
}
/**
 * A table's query string as its brackets read: `?search=ann&sort=-name,email&group=role&filter[verified]=1&filter[status][]=draft&tab=mine&page=2`. An empty `filter[]` clears the filters, so that their defaults don't apply. A key that a relation manager's name prefixes, `posts[search]=ann`, is that manager's table's, under its namespace. The server ignores an empty value and a key it doesn't know.
 *
 * This interface was referenced by `HalogenContractV1Query`'s JSON-Schema
 * via the `definition` "TableQueryString".
 */
export interface TableQueryString {
    /**
     * The search.
     */
    search?: string;
    /**
     * The searches of the columns searched on their own, by column name.
     */
    search_columns?: {
        [k: string]: string;
    };
    sort?: SortParam;
    group?: GroupParam;
    /**
     * The page.
     */
    page?: string;
    /**
     * The page of a cursor-paginated table.
     */
    cursor?: string;
    /**
     * The page size, one of the table's.
     */
    per_page?: string;
    /**
     * The total that the list counted before, which a visit to another of its pages carries so that the list doesn't count it again.
     */
    total?: string;
    /**
     * The open tab.
     */
    tab?: string;
    /**
     * The content locale that the table's translatable columns show.
     */
    locale?: string;
    layout?: ListLayout;
    /**
     * How many records each column of the board shows, by its value, at most the table's `maxSelectableRecords`.
     */
    limits?: {
        [k: string]: string;
    };
    calendar?: CalendarView;
    /**
     * The date that the calendar shows. The list holds the records that the view around it may show: those of its month and a week on each side for `month`, of the six days before and after for `week`, of the day for `day` and of its month for `agenda`, at most the table's `maxSelectableRecords`.
     */
    date?: string;
    /**
     * The filters' values, by filter name, and a query builder's rules under its name, `builder` unless it sets another.
     */
    filter?:
        | {
              builder?: QueryBuilderRule[];
              [k: string]: FilterParam | QueryBuilderRule[] | undefined;
          }
        | [''];
    [k: string]:
        | TableQueryString
        | string
        | {
              [k: string]: string;
          }
        | ListLayout
        | CalendarView
        | {
              builder?: QueryBuilderRule[];
              [k: string]: FilterParam | QueryBuilderRule[] | undefined;
          }
        | ['']
        | undefined;
}
/**
 * The JSON body of a bulk action's run, `POST {resource}/bulk-actions/{action}` and a relation manager's: the records that it runs on, beside the modal's input.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "BulkActionRun".
 */
export type BulkActionRun = BulkSelection & {
    /**
     * The modal's input, by field.
     */
    input: {
        [k: string]: unknown;
    };
};
/**
 * The records that a bulk action runs on: the selected ones by route key, with their versions for an action that requires them, or every record that the list's search, filters and tab match but those deselected since. Its parts stay open, so that `BulkActionRun` closes them with its `input`.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "BulkSelection".
 */
export type BulkSelection =
    | {
          /**
           * The route keys of the selected records.
           */
          keys: string[];
          /**
           * The selected records' versions as the page showed them, for an action that requires them: a run without them is refused, and a record that they leave out is one that changed since.
           */
          versions?: RecordVersions;
      }
    | {
          /**
           * Every record that the list's query matches.
           */
          all: true;
          /**
           * The route keys of the records deselected since. Without it, none was.
           */
          except?: string[];
      };
/**
 * How a renderer shows a file over the page.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "FileViewer".
 */
export type FileViewer = 'image' | 'pdf' | 'audio' | 'video';
/**
 * What a bulk action's run did with one selected record.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "Outcome".
 */
export type Outcome = 'succeeded' | 'rejected' | 'failed' | 'notAttempted';
/**
 * What the user may do to a record, as the `can` props name it.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "RecordAbility".
 */
export type RecordAbility = 'view' | 'update' | 'delete';
/**
 * A record's key: an integer within JSON's exact range, `-(2^53 - 1)` to `2^53 - 1`, or a string, as a key past that range, a UUID or a ULID always is.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "RecordKey".
 */
export type RecordKey = number | string;
/**
 * The version of a record, or of the page whose own form it is: the strong entity tag that the panel's HTTP API sends as its `ETag`, quotes included. It is opaque, so send it back as it came. Where a request names a version, `*` stands for whichever the record has.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "RecordVersion".
 */
export type RecordVersion = string;

/**
 * A record's values as the pages carry them, the keys and versions of records, what each record of a page allows, and what a bulk action's run did with a record.
 */
export interface HalogenContractV1Records {
    [k: string]: unknown;
}
/**
 * A column of a board as the list's query fills it.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "BoardColumnRecords".
 */
export interface BoardColumnRecords {
    /**
     * The title of the related record that a board by a relation has as the column.
     */
    label?: string;
    /**
     * How many of the matching records the column holds, of which the page has the first ones.
     */
    total: number;
    /**
     * The column's value as text, or none for the records without a value.
     */
    value: string | null;
}
/**
 * The names of the bulk actions that each record of the list's page allows, by route key. A
 * record without any can't be selected.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "BulkActionNames".
 */
export interface BulkActionNames {
    [k: string]: string[];
}
/**
 * The version of each record of a table's page, by route key, which a cell's write, a move and a bulk action's run send back. A table that writes no cell and moves no record holds only those that an action requiring versions may select.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "RecordVersions".
 */
export interface RecordVersions {
    [k: string]: RecordVersion;
}
/**
 * The values of a table's summaries, by column name and then by the summarizer's kind: a sum, an
 * average or a count as a number, or as text for a `Decimal`, whose average has the sum's scale with a tie
 * rounded away from zero, or a whole number past what a JavaScript number holds, and a range as its `min` and `max`. A summary of no values is `null`. A
 * count of an `IconColumn`'s icons carries each value's count under `icons` beside its own.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "ColumnSummaries".
 */
export interface ColumnSummaries {
    [k: string]: {
        /**
         * The average of the values that aren't empty.
         */
        average?: number | string | null;
        /**
         * The values of the column's `custom` summaries, by their names: a number, as text for a
         * `Decimal` or a whole number past what a JavaScript number holds, a moment or text, and `null`
         * for an aggregate of no values.
         */
        custom?: {
            [k: string]: number | string | null;
        };
        /**
         * How many records have a value.
         */
        count?: number;
        /**
         * For a count of its icons, how many records have each value that the column draws an icon for,
         * in the column's order: `true` then `false` for a `boolean` column, else its `icons`' values.
         */
        icons?: {
            count: number;
            /**
             * The value, as the records carry it.
             */
            value: unknown;
        }[];
        /**
         * The smallest and the largest value, as the records carry them.
         */
        range?: {
            max: number | string | null;
            min: number | string | null;
        };
        /**
         * The sum of the values.
         */
        sum?: number | string | null;
    };
}
/**
 * A stored file as an entry, a column or a file field shows it. The server tells an image, a PDF, audio and video by the file's first bytes, never by its name or the type that its disk reports, and only such a file has a `viewer`. HTML, SVG and XML are none of them, so a renderer offers every other file as a download. A file that its disk no longer has carries its `name` alone.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "FileDetails".
 */
export interface FileDetails {
    /**
     * The signed URL that downloads the file under its name.
     */
    downloadUrl?: string;
    /**
     * When `url` and `downloadUrl` expire, in seconds since the Unix epoch. A renderer asks for the prop that holds the file again rather than use them past it.
     */
    expiresAt?: number;
    /**
     * The name that the file had on the computer it came from, where the record keeps it, or the last segment of its path.
     */
    name: string;
    /**
     * The file's size, in bytes.
     */
    size?: number;
    /**
     * The MIME type that the file's first bytes show, such as `application/pdf`, which `url` serves it as.
     */
    type?: string;
    /**
     * The URL that shows the file in the page: signed, for an image, audio and video, or the panel's own for a PDF, which it serves without the sandbox that keeps some browsers from drawing one.
     */
    url?: string;
    /**
     * How a renderer shows the file over the page. Absent for one that it only downloads.
     */
    viewer?: FileViewer;
}
/**
 * The files that a record's `openable` file fields hold, by field and then by path, as `FileUrls` keys its URLs.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "FileDetailsByPath".
 */
export interface FileDetailsByPath {
    [k: string]: {
        [k: string]: FileDetails;
    };
}
/**
 * URLs of the files that a record's file fields hold, by field and then by path, which preview or
 * download them. A signed URL expires.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "FileUrls".
 */
export interface FileUrls {
    [k: string]: {
        [k: string]: string;
    };
}
/**
 * An image that an `ImageColumn` or an `ImageEntry` shows by its own name, such as one of a record's media.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "NamedImage".
 */
export interface NamedImage {
    /**
     * The text under the image in an `ImageEntry`, such as who took it. A column and a stack draw none.
     */
    caption?: string;
    /**
     * The image's text alternative.
     */
    name: string;
    /**
     * The URL that shows the image. Absent for a file that has no picture, which shows as an icon.
     */
    url?: string;
}
/**
 * What the user may do to each record of a table's page, by route key.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "RecordAbilities".
 */
export interface RecordAbilities {
    [k: string]: RecordAbility[];
}
/**
 * The records of one group on a page of a grouped list: they follow each other from `start`, and a
 * group goes on to the next page when the page ends inside it.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "RecordGroup".
 */
export interface RecordGroup {
    /**
     * How many of the page's records the group holds.
     */
    count: number;
    /**
     * The group's value as text, which tells the groups apart, or none for the records without a
     * value.
     */
    key: string | null;
    /**
     * The index on the page of the group's first record.
     */
    start: number;
    /**
     * The group's summaries, by column name, which the columns' summarizers fill.
     */
    summaries?: {
        [k: string]: unknown;
    };
    /**
     * What the group's row says: the value's label, a related record's title or a day in ISO 8601,
     * or none for the records without a value.
     */
    title: string | null;
}
/**
 * The neighbours of a record page's record in the list that the page's `list` query holds: the nearest
 * before and after it in the list's order whose same page the user may open, and its place among the
 * records that the list matches.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "RecordNavigation".
 */
export interface RecordNavigation {
    /**
     * The route key of the record after it, or none for the last.
     */
    next: string | null;
    /**
     * The record's place in the list, from 1, or none for a record that the list doesn't match and one past
     * the records that the backend counts.
     */
    position: number | null;
    /**
     * The route key of the record before it, or none for the first.
     */
    previous: string | null;
    /**
     * How many records the list matches, or none for more than the backend counts: the table's count
     * limit, and 10,000 at most.
     */
    total: number | null;
}
/**
 * How a bulk action's run went on one selected record.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "RecordOutcome".
 */
export interface RecordOutcome {
    /**
     * The record's route key, as the selection sent it.
     */
    key: string;
    /**
     * What the run did with the record.
     */
    outcome: Outcome;
    /**
     * Why the run rejected the record, failed on it or didn't attempt it, when it says.
     */
    reason?: string;
    /**
     * The record's title, when the run found the record.
     */
    title?: string;
}
/**
 * The route key of each record's parent in a list that shows as a tree, by the record's own route key. A
 * record without a parent isn't here. One whose parent the list doesn't hold, such as one in the
 * trash, is null.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "RecordParents".
 */
export interface RecordParents {
    [k: string]: string | null;
}
/**
 * The URLs that a table's `record_url` gives its rows, by route key: none for a row that isn't a
 * link. A row the table gives no URL links to its record's page. A resource without
 * an edit page gives a row that the user may update the View page's URL, or none without that page either.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "RecordUrls".
 */
export interface RecordUrls {
    [k: string]: string | null;
}
/**
 * A record's attributes, by column name, as the record's pages and tables receive them (D11), beside what the server adds under keys that start with `$`. The columns are the host's, so the object is open: an extension point. A key past `2^53 - 1` arrives as a string. A column of the several records that a relationship relates is the list of their values, without one for a record that has none.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "ResourceRecord".
 */
export interface ResourceRecord {
    /**
     * What the columns' closures, such as `TextColumn::tooltip_with`, give the record's cells, by column name, on a list's row.
     */
    $cells?: {
        [k: string]: CellState;
    };
    /**
     * The color that the table's `recordColor` gives the record, which tints its row and its card on a phone or a board.
     */
    $color?: Color;
    /**
     * The ISO 4217 code of the currency of each entry whose amount is in the record's own, by name. An amount that the record gives no currency isn't among them.
     */
    $currencies?: {
        [k: string]: string;
    };
    /**
     * What the closures of each entry, such as `TextEntry::tooltip_with`, give the record's value, by name.
     */
    $entries?: {
        [k: string]: EntryState;
    };
    /**
     * The HTML that the server rendered and sanitized for each text entry with `html` beside a field of its name, by name, on a create or edit page, where the record holds the field's own value under the name. An entry without a text isn't among them, nor one of a translatable field, which holds a text for each locale: it shows the field's value as text.
     */
    $html?: {
        [k: string]: string;
    };
    /**
     * The color that the list's layout gives the record in place of its own `color`, on the row of a list that `?layout=calendar` lays out.
     */
    $layoutColor?: Color;
    /**
     * The content locale that gave each translatable column's or entry's value, by name, where the shown locale had none and the translation driver fell back to another.
     */
    $locales?: {
        [k: string]: string;
    };
    /**
     * The value that fills the bar of each progress column or entry whose maximum is the record's own, by name: a number, or the text of an exact one. A maximum that the record lacks, or that its column withholds from the user, isn't among them.
     */
    $maxValues?: {
        [k: string]: number | string;
    };
    /**
     * The URL that answers the `RecordPeek` of the related record of each entry that peeks at it, by name. A record that the user may not view isn't among them.
     */
    $peeks?: {
        [k: string]: string;
    };
    /**
     * The record's version, which a save of its form sends in `If-Match`. Absent for a resource that checks no versions.
     */
    $version?: RecordVersion;
    /**
     * The record's title, which its pages and toasts show in place of its title attribute: what the resource's `record_title` gives the record, or the value of a title attribute that the translation driver translates, in the content locale that the page shows or the driver's fallback, and empty where neither holds one.
     */
    $title?: string;
    [k: string]: unknown;
}
/**
 * The summaries of a list's columns: over the records of the page, when they aren't all the
 * matching records, and over all the records that the query matches.
 *
 * This interface was referenced by `HalogenContractV1Records`'s JSON-Schema
 * via the `definition` "TableSummaries".
 */
export interface TableSummaries {
    /**
     * The summaries of all the records that the list's search, filters and tab match: none for a
     * table over a source whose page holds only some of them.
     */
    all: ColumnSummaries | null;
    /**
     * The summaries of the page's records, which a list with one page, or one that scrolls on
     * without pages, has none of.
     */
    page?: ColumnSummaries;
}
/**
 * An entry of a list of actions: an action, or a group of them.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ActionItem".
 */
export type ActionItem = Action | ActionGroup;
/**
 * The size of an action's trigger, as Filament's `Size` sets it.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ActionSize".
 */
export type ActionSize = 'xs' | 'sm' | 'md' | 'lg';
/**
 * How an action's trigger shows, as Filament's `button()`, `link()`, `iconButton()` and `badge()`
 * set it.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ActionView".
 */
export type ActionView = 'button' | 'link' | 'iconButton' | 'badge';
/**
 * A row of actions among a form's components, such as a button under the address fields that fills
 * the venue's place on the map. It writes nothing.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Actions".
 */
export type Actions = Visibility & {
    /**
     * The actions, in order.
     */
    actions: FormAction[];
    /**
     * Where the row sits in its parent's grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its parent's grid columns the row spans. It defaults to all of them.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its parent's grid that the row starts at.
     */
    columnStart?: ResponsiveCount;
};
/**
 * The place among a page's components where the user's AI access shows: their personal access
 * tokens, with New token and Revoke, and the AI clients that they connected. The page sends the
 * state as its `aiAccess` prop, which the component draws. It writes nothing.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "AiAccess".
 */
export type AiAccess = Visibility & {
    /**
     * Where the section sits in its parent's grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its parent's grid columns the section spans. It defaults to all of them.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its parent's grid that the section starts at.
     */
    columnStart?: ResponsiveCount;
};
/**
 * How a column's header and cells align their content: at the start of the line, which is the
 * default, in its center, or at its end, as numbers do.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Alignment".
 */
export type Alignment = 'start' | 'center' | 'end';
/**
 * How a phone's keyboard capitalizes what is typed, the HTML `autocapitalize` attribute.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Autocapitalize".
 */
export type Autocapitalize = 'none' | 'sentences' | 'words' | 'characters';
/**
 * A token of the HTML `autocomplete` attribute, which tells the browser what it may fill an input
 * with (WHATWG HTML, Autofill).
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Autocomplete".
 */
export type Autocomplete =
    | 'off'
    | 'on'
    | 'name'
    | 'honorific-prefix'
    | 'given-name'
    | 'additional-name'
    | 'family-name'
    | 'honorific-suffix'
    | 'nickname'
    | 'email'
    | 'username'
    | 'new-password'
    | 'current-password'
    | 'one-time-code'
    | 'organization-title'
    | 'organization'
    | 'street-address'
    | 'address-line1'
    | 'address-line2'
    | 'address-line3'
    | 'address-level4'
    | 'address-level3'
    | 'address-level2'
    | 'address-level1'
    | 'country'
    | 'country-name'
    | 'postal-code'
    | 'cc-name'
    | 'cc-number'
    | 'cc-exp'
    | 'cc-csc'
    | 'transaction-currency'
    | 'transaction-amount'
    | 'language'
    | 'bday'
    | 'sex'
    | 'tel'
    | 'tel-national'
    | 'url'
    | 'photo';
/**
 * A list of blocks, each of one of its `blocks`' types and filling that block's form. The value is a
 * JSON array of `{ "type": .., "data": .. }` objects, `data` holding the values of the block's
 * fields by name, and a block's errors are keyed by its path, such as `content.0.data.title`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Builder".
 */
export type Builder = FieldBase & {
    /**
     * The label of the button that adds a block. The renderer's default is the catalog's.
     */
    addActionLabel?: string;
    /**
     * Whether a button between two blocks adds one there.
     */
    addBetween?: boolean;
    /**
     * Whether each block's heading carries its type's icon, which the picker shows anyway.
     */
    blockIcons?: boolean;
    /**
     * Whether each block shows its values as a View page would, and its form only once the user
     * edits it.
     */
    blockPreviews?: boolean;
    /**
     * The types of block that the list takes, in the order the renderer offers them.
     */
    blocks: BuilderBlock[];
    /**
     * Whether the user may add a copy of a block after it.
     */
    cloneable?: boolean;
    /**
     * Whether collapsible blocks start collapsed.
     */
    collapsed?: boolean;
    /**
     * Whether the user can collapse each block.
     */
    collapsible?: boolean;
    /**
     * The most blocks the list takes, past which it can't add one.
     */
    maxItems?: number;
    /**
     * The fewest blocks the list takes.
     */
    minItems?: number;
    /**
     * Whether deleting a block asks the user to confirm first.
     */
    requiresDeleteConfirmation?: boolean;
    /**
     * Whether the picker filters the types of block by label as the user types.
     */
    searchable?: boolean;
    /**
     * Prevents adding to the list.
     */
    withoutAdding?: boolean;
    /**
     * Prevents deleting from the list.
     */
    withoutDeleting?: boolean;
    /**
     * Keeps the list in its original order.
     */
    withoutReordering?: boolean;
    /**
     * Whether the handle alone moves a block, without the buttons that move it up and down.
     */
    withoutReorderingButtons?: boolean;
};
/**
 * The name of one of Halogen's built-in actions, which the renderer shows in the panel's own words.
 * `EditAction` and `ViewAction` lead to a record's pages, `DeleteAction` deletes a record, and
 * `DeleteBulkAction`, named `delete` among the bulk actions, deletes the selected records. A
 * relation manager's table also creates a related record (`CreateAction`), links one
 * (`AttachAction`, `AssociateAction`) and unlinks one (`DetachAction`, `DissociateAction`). A
 * resource's list downloads its records (`export`) and writes them from a file (`import`). A
 * resource that soft-deletes its records restores them (`RestoreAction`, `RestoreBulkAction`) and
 * deletes them for good (`ForceDeleteAction`, `ForceDeleteBulkAction`). Any
 * other action's name is the host's, which the renderer can't know, and which can't be one of these.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "BuiltinActionName".
 */
export type BuiltinActionName =
    | 'edit'
    | 'view'
    | 'delete'
    | 'create'
    | 'attach'
    | 'detach'
    | 'associate'
    | 'dissociate'
    | 'export'
    | 'import'
    | 'restore'
    | 'force-delete';
/**
 * A column that Halogen ships, with typed props. It converts into the open `Column` that a table
 * carries, and the renderer tells built-ins apart by their `component`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "BuiltinColumn".
 */
export type BuiltinColumn =
    | ({
          component: 'TextColumn';
      } & TextColumn)
    | ({
          component: 'IconColumn';
      } & IconColumn)
    | ({
          component: 'ImageColumn';
      } & ImageColumn)
    | ({
          component: 'ColorColumn';
      } & ColorColumn)
    | ({
          component: 'ToggleColumn';
      } & ToggleColumn)
    | ({
          component: 'CheckboxColumn';
      } & CheckboxColumn)
    | ({
          component: 'SelectColumn';
      } & SelectColumn)
    | ({
          component: 'TextInputColumn';
      } & TextInputColumn)
    | ({
          component: 'ProgressColumn';
      } & ProgressColumn)
    | ({
          component: 'SparklineColumn';
      } & SparklineColumn);
/**
 * A column that shows its value as text, or as a badge, a number in the viewer's locale and a
 * timestamp as a date. A list shows its items, separated by commas or one per line.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "TextColumn".
 */
export type TextColumn = ColumnBase &
    TextFormat & {
        /**
         * The name of the record action that a click on the cell runs, when the record offers it.
         */
        action?: string;
        /**
         * The value shown for a missing value, formatted as any other.
         */
        default?: unknown;
        /**
         * The record's attribute shown, smaller, below the value.
         */
        description?: string;
        /**
         * The icons of the values, which win over `icon`: in the value's badge, or before a single value shown as text. The icon that a record's cell state carries wins over both.
         */
        icons?: ValueIcon[];
        /**
         * Whether the value is one that the server computes apart from the record, which the cell shows a
         * placeholder for until the page's `lazyStates` holds it.
         */
        lazy?: boolean;
        /**
         * Whether the URL that a row carries for the cell opens in a new tab.
         */
        openUrlInNewTab?: boolean;
        /**
         * The text shown, muted, for a missing value.
         */
        placeholder?: string;
        /**
         * The summaries of the column that the table's footer and its group rows show, in order.
         */
        summarizers?: Summarizer[];
        /**
         * Text shown on hover or focus of a cell.
         */
        tooltip?: string;
        /**
         * Whether a click on the cell does nothing, rather than what a click on its row does.
         */
        withoutClick?: boolean;
    };
/**
 * A column that shows its value as an icon: a check or a cross for a `bool`, the icon that
 * `icons` names for the value, or without `icons`, the icon that the value itself names.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "IconColumn".
 */
export type IconColumn = ColumnBase & {
    /**
     * Whether `true` shows `trueIcon` in `trueColor` and `false` shows `falseIcon` in `falseColor`.
     */
    boolean?: boolean;
    /**
     * The colors of the cells by their value, unless the column is `boolean`.
     */
    colors?: ValueColor[];
    /**
     * The color of `false`. It defaults to gray.
     */
    falseColor?: Color;
    /**
     * The icon of `false`. It defaults to a cross.
     */
    falseIcon?: Icon;
    /**
     * Whether an icon shows alone, with its value's label on hover and focus.
     */
    iconOnly?: boolean;
    /**
     * The icons of the cells by their value, unless the column is `boolean`.
     */
    icons?: ValueIcon[];
    /**
     * The words of the values, which show beside their icons, or with `iconOnly`, on hover and
     * focus of them. They also name the icons to assistive technology.
     */
    labels?: ValueLabel[];
    /**
     * Whether the URL that a row carries for the cell opens in a new tab.
     */
    openUrlInNewTab?: boolean;
    /**
     * The size of each icon. It defaults to large.
     */
    size?: IconSize;
    /**
     * The summaries of the column that the table's footer and its group rows show, in order: a
     * `count`, which may count each icon apart.
     */
    summarizers?: Summarizer[];
    /**
     * The color of `true`. It defaults to success.
     */
    trueColor?: Color;
    /**
     * The icon of `true`. It defaults to a check.
     */
    trueIcon?: Icon;
    /**
     * Whether the icons of a list wrap onto more lines, rather than staying on one.
     */
    wrap?: boolean;
};
/**
 * A column that shows the image at its value's URL, or a stack of the images of a list of URLs.
 * Each image has `alt` as its text alternative, or is `decorative` and has none. The value may be a list of `NamedImage`s, whose own names describe them.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ImageColumn".
 */
export type ImageColumn = ColumnBase & {
    /**
     * The text alternative of each image.
     */
    alt?: string;
    /**
     * Whether the images are cropped to circles.
     */
    circular?: boolean;
    /**
     * Whether the images are decorative, with an empty `alt`, so assistive technology skips them.
     */
    decorative?: boolean;
    /**
     * The URL of the image shown for a missing value.
     */
    defaultUrl?: string;
    /**
     * The width of each image, in CSS pixels. Without one, an image keeps its aspect ratio at its
     * height.
     */
    imageWidth?: number;
    /**
     * Whether the images are ones that the server loads apart from the record, which the cell shows a
     * placeholder for until the page's `lazyStates` holds them.
     */
    lazy?: boolean;
    /**
     * How many images of a list show, followed by how many more there are.
     */
    limit?: number;
    /**
     * Whether the URL that a row carries for the cell opens in a new tab.
     */
    openUrlInNewTab?: boolean;
    /**
     * Whether an image opens over the page, where the user zooms it and goes on to the others. Each image that the server checked is a `FileDetails` in the value in place of its URL.
     */
    openable?: boolean;
    /**
     * How far each stacked image overlaps the one before it, in CSS pixels. It defaults to 8.
     */
    overlap?: number;
    /**
     * The width of the ring around each stacked image, in CSS pixels. It defaults to 2.
     */
    ring?: number;
    /**
     * The height of each image, in CSS pixels. It defaults to 40.
     */
    size?: number;
    /**
     * Whether the images are cropped to squares.
     */
    square?: boolean;
    /**
     * Whether the images of a list overlap.
     */
    stacked?: boolean;
    /**
     * Whether the images of a list wrap onto more lines, rather than staying on one.
     */
    wrap?: boolean;
};
/**
 * A column that shows its value, a CSS color such as `#2563eb`, as a swatch named by the color. A
 * list shows a swatch per color.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ColorColumn".
 */
export type ColorColumn = ColumnBase & {
    /**
     * Whether a button copies the color to the clipboard.
     */
    copyable?: boolean;
    /**
     * Whether the swatches of a list wrap onto more lines, rather than staying on one.
     */
    wrap?: boolean;
};
/**
 * A column whose cell is an on/off switch that writes the record's boolean column, through the
 * column-update endpoint, as it is flipped.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ToggleColumn".
 */
export type ToggleColumn = ColumnBase & {
    /**
     * The switch's color while it is off. It defaults to `gray`.
     */
    offColor?: Color;
    /**
     * The icon in the switch's thumb while it is off.
     */
    offIcon?: Icon;
    /**
     * The switch's color while it is on. It defaults to `primary`.
     */
    onColor?: Color;
    /**
     * The icon in the switch's thumb while it is on.
     */
    onIcon?: Icon;
    /**
     * Whether the cell shows the new value only once the server saved it, rather than at once.
     */
    withoutOptimistic?: boolean;
};
/**
 * A column whose cell is a checkbox that writes the record's boolean column, through the
 * column-update endpoint, as it is checked.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "CheckboxColumn".
 */
export type CheckboxColumn = ColumnBase & {
    /**
     * Whether the cell shows the new value only once the server saved it, rather than at once.
     */
    withoutOptimistic?: boolean;
};
/**
 * A column whose cell is a select that writes the record's column, through the column-update
 * endpoint, as an option is chosen: one of `options`, or with `relationship`, one of a related
 * model's records.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "SelectColumn".
 */
export type SelectColumn = ColumnBase & {
    /**
     * The values of the options that are shown but can't be chosen.
     */
    disabledOptions?: string[];
    /**
     * Whether the column takes `null`, which the cell sends when the choice is cleared.
     */
    nullable?: boolean;
    /**
     * The options, in the order they are shown.
     */
    options?: SelectOption[];
    /**
     * The text shown while nothing is chosen, in place of the catalog's.
     */
    placeholder?: string;
    /**
     * The related model whose records the cell chooses from, in place of `options`: the
     * column-options endpoint serves them a page at a time as the user searches, and each row's
     * cell state labels the record that its value keys.
     */
    relationship?: Relationship;
    /**
     * Whether the user can filter the options by typing.
     */
    searchableOptions?: boolean;
    /**
     * Whether the cell shows the new value only once the server saved it, rather than at once.
     */
    withoutOptimistic?: boolean;
    /**
     * Whether the user can't go back to no choice once one is made, even on a nullable column.
     */
    withoutSelectablePlaceholder?: boolean;
};
/**
 * A column whose cell is a single-line input that writes the record's column, through the
 * column-update endpoint, as the input is left or Enter is pressed. A number input's value is a
 * JSON number, or `null` for an empty input.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "TextInputColumn".
 */
export type TextInputColumn = ColumnBase & {
    /**
     * The keyboard that the browser shows.
     */
    inputMode?: InputMode;
    /**
     * Whether the column takes `null`, which the cell sends for an empty input.
     */
    nullable?: boolean;
    /**
     * The text shown while the input is empty.
     */
    placeholder?: string;
    /**
     * Text shown before the input, such as a currency's sign.
     */
    prefix?: string;
    /**
     * An icon shown before the input, after the prefix.
     */
    prefixIcon?: Icon;
    /**
     * The color of the prefix icon.
     */
    prefixIconColor?: Color;
    /**
     * The interval a number input's arrows step by.
     */
    step?: number;
    /**
     * Text shown after the input, such as a unit.
     */
    suffix?: string;
    /**
     * An icon shown after the input, before the suffix.
     */
    suffixIcon?: Icon;
    /**
     * The color of the suffix icon.
     */
    suffixIconColor?: Color;
    /**
     * The summaries of the column that the table's footer and its group rows show, in order.
     */
    summarizers?: Summarizer[];
    /**
     * The input's `type`. It defaults to `text`.
     */
    type?: TextInputType;
    /**
     * Whether the cell shows the new value only once the server saved it, rather than at once.
     */
    withoutOptimistic?: boolean;
};
/**
 * A column that shows a number as a bar that fills as the value nears its maximum, beside both as text, as "6 of 80".
 * A value above the maximum fills the bar and one below zero leaves it empty, and the text keeps the value
 * as it is.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ProgressColumn".
 */
export type ProgressColumn = ColumnBase & {
    /**
     * The color of the bar, or with `thresholds`, of the bar below the lowest. Without either, the bar
     * is `primary`, and `success` once it is full.
     */
    color?: Color;
    /**
     * The value that fills the bar, when every record has the same. A maximum of the record's own arrives in its
     * `$maxValues`, which wins. Without a maximum above zero, the column shows its value and no bar.
     */
    maxValue?: number;
    /**
     * The text shown for a blank value.
     */
    placeholder?: string;
    /**
     * The summaries of the column that the table's footer and its group rows show, in order.
     */
    summarizers?: Summarizer[];
    /**
     * The colors of the bar from a share of its maximum up, where the highest that the value reaches
     * wins.
     */
    thresholds?: ProgressThreshold[];
};
/**
 * A column that draws the record's values, an array of numbers in the order of time, such as a section's posts
 * per week, as a line without axes. Its text alternative gives the lowest, the highest and the last value. `null` and an empty array show the placeholder.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "SparklineColumn".
 */
export type SparklineColumn = ColumnBase & {
    /**
     * The color of the line, `primary` unless set.
     */
    color?: Color;
    /**
     * Whether the values are ones that the server loads apart from the record, which the cell shows a
     * placeholder for until the page's `lazyStates` holds them.
     */
    lazy?: boolean;
    /**
     * The text shown for a record without values.
     */
    placeholder?: string;
};
/**
 * A component that Halogen ships, with typed props. It converts into the open `Component` that a
 * `Form` carries, and the renderer tells built-ins apart by their `component`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "BuiltinComponent".
 */
export type BuiltinComponent =
    | ({
          component: 'TextInput';
      } & TextInput)
    | ({
          component: 'Textarea';
      } & Textarea)
    | ({
          component: 'Select';
      } & Select)
    | ({
          component: 'Toggle';
      } & Toggle)
    | ({
          component: 'DateTimePicker';
      } & DateTimePicker)
    | ({
          component: 'Checkbox';
      } & Checkbox)
    | ({
          component: 'Radio';
      } & Radio)
    | ({
          component: 'Hidden';
      } & Hidden)
    | ({
          component: 'TextEntry';
      } & TextEntry)
    | ({
          component: 'Section';
      } & Section)
    | ({
          component: 'Grid';
      } & Grid)
    | ({
          component: 'ToggleButtons';
      } & ToggleButtons)
    | ({
          component: 'TagsInput';
      } & TagsInput)
    | ({
          component: 'KeyValue';
      } & KeyValue)
    | ({
          component: 'ColorPicker';
      } & ColorPicker)
    | ({
          component: 'IconPicker';
      } & IconPicker)
    | ({
          component: 'PhoneInput';
      } & PhoneInput)
    | ({
          component: 'TimePicker';
      } & TimePicker)
    | ({
          component: 'CheckboxList';
      } & CheckboxList)
    | ({
          component: 'Fieldset';
      } & Fieldset)
    | ({
          component: 'Group';
      } & Group)
    | ({
          component: 'Callout';
      } & Callout)
    | ({
          component: 'Tabs';
      } & Tabs)
    | ({
          component: 'Tab';
      } & Tab)
    | ({
          component: 'Wizard';
      } & Wizard)
    | ({
          component: 'Step';
      } & Step)
    | ({
          component: 'FileUpload';
      } & FileUpload)
    | ({
          component: 'IconEntry';
      } & IconEntry)
    | ({
          component: 'KeyValueEntry';
      } & KeyValueEntry)
    | ({
          component: 'ImageEntry';
      } & ImageEntry)
    | ({
          component: 'RepeatableEntry';
      } & RepeatableEntry)
    | ({
          component: 'RichEditor';
      } & RichEditor)
    | ({
          component: 'MarkdownEditor';
      } & MarkdownEditor)
    | ({
          component: 'Repeater';
      } & Repeater)
    | ({
          component: 'Builder';
      } & Builder)
    | ({
          component: 'Actions';
      } & Actions)
    | ({
          component: 'DateRangePicker';
      } & DateRangePicker)
    | ({
          component: 'Slider';
      } & Slider)
    | ({
          component: 'CodeEditor';
      } & CodeEditor)
    | ({
          component: 'Flex';
      } & Flex)
    | ({
          component: 'FusedGroup';
      } & FusedGroup)
    | ({
          component: 'EmptyState';
      } & EmptyState)
    | ({
          component: 'AiAccess';
      } & AiAccess)
    | ({
          component: 'Text';
      } & TextPrime)
    | ({
          component: 'Icon';
      } & IconPrime)
    | ({
          component: 'Image';
      } & ImagePrime)
    | ({
          component: 'UnorderedList';
      } & UnorderedList)
    | ({
          component: 'TreeSelect';
      } & TreeSelect)
    | ({
          component: 'ColorEntry';
      } & ColorEntry)
    | ({
          component: 'CodeEntry';
      } & CodeEntry)
    | ({
          component: 'OneTimeCodeInput';
      } & OneTimeCodeInput)
    | ({
          component: 'ProgressEntry';
      } & ProgressEntry)
    | ({
          component: 'SparklineEntry';
      } & SparklineEntry)
    | ({
          component: 'FileEntry';
      } & FileEntry);
/**
 * A single-line input of text or a number. A number input's value is a JSON number, or `null` for
 * an empty input.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "TextInput".
 */
export type TextInput = FieldBase & {
    /**
     * How a phone's keyboard capitalizes what is typed.
     */
    autocapitalize?: Autocapitalize;
    /**
     * What the browser may fill the input with, an `autocomplete` token such as `username` or
     * `current-password`. A password defaults to `new-password`.
     */
    autocomplete?: Autocomplete;
    /**
     * Whether a button beside the input copies its value to the clipboard.
     */
    copyable?: boolean;
    /**
     * The ISO 4217 code of the currency of a money input, as in `"VND"`. The input reads and
     * groups the amount in the page's formatting locale, with the currency's decimal places, shows
     * the currency's symbol where the locale writes it, and keeps a JSON number.
     */
    currency?: string;
    /**
     * Values that the browser suggests as the user types, from which they may still differ.
     */
    datalist?: string[];
    /**
     * The keyboard that the browser shows. A number input whose mode is `numeric` steps by 1.
     */
    inputMode?: InputMode;
    /**
     * The mask that the input shows its value through, which the value itself doesn't hold.
     */
    mask?: Mask;
    /**
     * The most characters the value may have.
     */
    maxLength?: number;
    /**
     * The largest number a number input takes.
     */
    maxValue?: number;
    /**
     * The merge tags that a menu beside the input inserts at the caret. The value holds a tag as the text
     * `{{ name }}`, which the application fills, and a value with a tag that isn't listed is invalid.
     */
    mergeTags?: MergeTag[];
    /**
     * The fewest characters the value may have.
     */
    minLength?: number;
    /**
     * The smallest number a number input takes.
     */
    minValue?: number;
    /**
     * Whether the value counts the minor unit of its `currency`, as an amount stored in cents. The input shows and reads the amount itself, with the digits that ISO 4217 gives that currency, so `1999` is 19.99 for `USD`, 1,999 for `JPY` and 1.999 for `KWD`, and rounds what is typed to a whole minor unit. `minValue`, `maxValue`, `step` and `default` count the minor unit too. Without a `step`, the arrows step by one of the currency.
     */
    minorUnits?: boolean;
    /**
     * Whether the column takes `null`, which the renderer sends for an empty input.
     */
    nullable?: boolean;
    /**
     * A regex that the whole value must match, as the input's `pattern` checks it. A built-in rule's is anchored at
     * both ends, such as `^[\p{L}\p{M}\p{N}_\-]+$` for letters, digits, dashes and underscores.
     */
    pattern?: string;
    /**
     * Text shown before the input, such as a URL's start.
     */
    prefix?: string;
    /**
     * An icon shown before the input, after the prefix.
     */
    prefixIcon?: Icon;
    /**
     * Whether a button shows and hides a password as typed.
     */
    revealable?: boolean;
    /**
     * The interval a number input's arrows step by. Without it, an integer steps by 1 and a decimal
     * takes any value.
     */
    step?: number;
    /**
     * Text shown after the input, such as a unit.
     */
    suffix?: string;
    /**
     * An icon shown after the input, before the suffix.
     */
    suffixIcon?: Icon;
    /**
     * The input's `type`. It defaults to `text`.
     */
    type?: TextInputType;
};
/**
 * A multi-line text input.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Textarea".
 */
export type Textarea = FieldBase & {
    /**
     * Whether the input grows with its text.
     */
    autosize?: boolean;
    /**
     * How many characters wide the input is. Without it, the input fills its column.
     */
    cols?: number;
    /**
     * The most characters the value may have.
     */
    maxLength?: number;
    /**
     * The fewest characters the value may have.
     */
    minLength?: number;
    /**
     * Whether the column takes `null`, which the renderer sends for an empty input.
     */
    nullable?: boolean;
    /**
     * How many lines of text the input shows. It defaults to the browser's.
     */
    rows?: number;
    /**
     * Whether the input asks Grammarly's extension to leave it alone, as for code or a log.
     */
    withoutGrammarly?: boolean;
};
/**
 * A choice among options, or among the records of a related model.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Select".
 */
export type Select = FieldBase & {
    /**
     * Whether the options are `true` and `false`, which the renderer labels with the catalog's
     * `values.true` and `values.false` and sends as booleans.
     */
    boolean?: boolean;
    /**
     * Whether the user may create a related record in a modal, through the related resource's
     * form, which the field's option-form endpoint serves and saves, and choose it.
     */
    createOptionForm?: boolean;
    /**
     * The values of the options that are shown but can't be chosen.
     */
    disabledOptions?: string[];
    /**
     * Whether, in a list's items, the options that another item of the list chose are shown but
     * can't be chosen.
     */
    distinctSiblingOptions?: boolean;
    /**
     * Whether the user may edit the chosen related record in a modal, through the related resource's
     * form, which the field's option-form endpoint serves and saves.
     */
    editOptionForm?: boolean;
    /**
     * The text shown when there is no option to choose, or a search finds none, in place of the
     * catalog's.
     */
    emptyMessage?: string;
    /**
     * The most options that a multiple select takes.
     */
    maxItems?: number;
    /**
     * The fewest options that a multiple select takes.
     */
    minItems?: number;
    /**
     * Whether the user chooses several options, which the field writes as a list.
     */
    multiple?: boolean;
    /**
     * Whether the column takes `null`, which the renderer sends when the choice is cleared.
     */
    nullable?: boolean;
    /**
     * The options shown under a heading, in the order they are shown.
     */
    optionGroups?: OptionGroup[];
    /**
     * The options, in the order they are shown, before those of the groups.
     */
    options?: SelectOption[];
    /**
     * The fields whose values the options depend on, which the renderer loads them for from the
     * field-options endpoint.
     */
    optionsFrom?: OptionsFrom;
    /**
     * The codes that are the options, such as every country's.
     */
    optionsSource?: OptionsSource;
    /**
     * The side that the list opens on. Without one, it opens below, or above where there is no room
     * below.
     */
    position?: SelectPosition;
    /**
     * Text shown before the select.
     */
    prefix?: string;
    /**
     * An icon shown before the select, after the prefix.
     */
    prefixIcon?: Icon;
    /**
     * The relationship whose related records are the options, when the field edits one.
     */
    relationship?: Relationship;
    /**
     * Whether the user orders the chosen options of a multiple select, which the field writes in
     * that order.
     */
    reorderable?: boolean;
    /**
     * How long, in milliseconds, the user's typing pauses before a search goes to the server.
     */
    searchDebounce?: number;
    /**
     * Whether the server finds the options as the user types, from the field-options endpoint's
     * `?search=`, rather than the select holding them. With `optionsFrom`, each search carries the
     * values of those fields as `parent`, the select offers nothing while one of them has no value,
     * and a change of one clears the choice, as the type of a polymorphic relation does its record.
     */
    searchResults?: boolean;
    /**
     * Whether the user can filter the options by typing.
     */
    searchable?: boolean;
    /**
     * Text shown after the select.
     */
    suffix?: string;
    /**
     * An icon shown after the select, before the suffix.
     */
    suffixIcon?: Icon;
    /**
     * Whether the user may choose from the related resource's table in a modal, with its search, sort,
     * filters and tabs, which the field's table endpoint serves.
     */
    tableSelect?: boolean;
    /**
     * The modals that the record select of a polymorphic relation opens for each of its types, by
     * the morph name that the type field holds: the select offers the chosen type's alone, and its
     * option-form and table endpoints take the type as `parent`. A type that offers the user none is
     * left out.
     */
    typeModals?: {
        [k: string]: OptionModals;
    };
    /**
     * Whether the user can't go back to no choice once one is made, even on a nullable column.
     */
    withoutSelectablePlaceholder?: boolean;
};
/**
 * An on/off switch.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Toggle".
 */
export type Toggle = FieldBase & {
    /**
     * Whether the switch must be on, as Laravel's `accepted` rule checks, such as for agreeing to
     * terms.
     */
    accepted?: boolean;
    /**
     * Whether the label sits beside the switch, rather than above it as other fields' labels do.
     */
    inline?: boolean;
    /**
     * The switch's color while it is off. It defaults to `gray`.
     */
    offColor?: Color;
    /**
     * The icon in the switch's thumb while it is off.
     */
    offIcon?: Icon;
    /**
     * The switch's color while it is on. It defaults to `primary`.
     */
    onColor?: Color;
    /**
     * The icon in the switch's thumb while it is on.
     */
    onIcon?: Icon;
};
/**
 * A date and time input, which a date picker is too: a text input of the date with a calendar in a
 * popup, and an input of the time, or with `native`, the browser's own input. The wire carries an
 * instant as an RFC 3339 string, or without a time, a calendar date as `YYYY-MM-DD`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "DateTimePicker".
 */
export type DateTimePicker = FieldBase & {
    /**
     * The dates that can't be picked, as `YYYY-MM-DD`.
     */
    disabledDates?: string[];
    /**
     * The day the calendar's weeks start on, from 0 for Sunday to 6 for Saturday, or the locale's.
     */
    firstDayOfWeek?: number;
    /**
     * How wide the date's input is at most, a CSS length that fits a date rather than the whole
     * column: `10rem`, or `11rem` with a suffix icon. A narrower container narrows it.
     */
    inputWidth: string;
    /**
     * The latest date the input accepts, as `YYYY-MM-DD`. An instant's date is its date in UTC.
     */
    maxDate?: string;
    /**
     * The earliest date the input accepts, as `YYYY-MM-DD`. An instant's date is its date in UTC.
     */
    minDate?: string;
    /**
     * The step of the minutes: the time's minute is a multiple of it.
     */
    minutesStep?: number;
    /**
     * Whether the input is the browser's own date and time input rather than the calendar.
     */
    native?: boolean;
    /**
     * The icon before the input.
     */
    prefixIcon?: Icon;
    /**
     * The icon after the input.
     */
    suffixIcon?: Icon;
    /**
     * The IANA time zone, such as `Asia/Ho_Chi_Minh`, that the input shows an instant in, rather
     * than the browser's. The wire still carries the instant in UTC.
     */
    timezone?: string;
    /**
     * Whether the input picks hours and minutes only, without seconds.
     */
    withoutSeconds?: boolean;
    /**
     * Whether the input picks a date only. Its value is then the date itself, which no time zone
     * shifts.
     */
    withoutTime?: boolean;
    /**
     * Whether the input picks a wall time, a date and a time of day that no time zone shifts. Its
     * value is then `YYYY-MM-DDTHH:MM:SS`, without an offset, and the input names no time zone.
     */
    withoutTimezone?: boolean;
};
/**
 * A checkbox with its label beside it.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Checkbox".
 */
export type Checkbox = FieldBase & {
    /**
     * Whether the box must be checked, as Laravel's `accepted` rule checks, such as for terms.
     */
    accepted?: boolean;
};
/**
 * A choice of one option among radio buttons, all shown at once.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Radio".
 */
export type Radio = FieldBase & {
    /**
     * Whether the options are `true` and `false`, which the renderer sends as booleans rather than
     * as the text of their values.
     */
    boolean?: boolean;
    /**
     * Whether each option is drawn as a card, with its icon beside its label and its description under it.
     */
    cards?: boolean;
    /**
     * How many columns the options are laid out in at each size of their container. One below the first.
     */
    columns?: ResponsiveCount;
    /**
     * The text shown under an option's label, keyed by the option's value.
     */
    descriptions?: {
        [k: string]: string;
    };
    /**
     * The values of the options that show but can't be chosen, which the server refuses too.
     */
    disabledOptions?: string[];
    /**
     * The order the options fill the columns in. It defaults to across, row by row.
     */
    gridDirection?: GridDirection;
    /**
     * The icon on an option's card, keyed by the option's value.
     */
    icons?: {
        [k: string]: Icon;
    };
    /**
     * Whether the options are laid out in a row rather than stacked.
     */
    inline?: boolean;
    /**
     * Whether the column takes `null`, which the renderer sends when no option is chosen.
     */
    nullable?: boolean;
    /**
     * The options, in the order they are shown. A `boolean` radio without options offers `true`
     * and `false`, which the renderer labels with the catalog's `values.true` and `values.false`.
     */
    options?: SelectOption[];
    /**
     * The fields whose values the options depend on, which the renderer loads them for from the
     * field-options endpoint.
     */
    optionsFrom?: OptionsFrom;
};
/**
 * A field that shows nothing and writes its value: the record's own on the edit page, or its
 * `default` on the create page. The value is client-controlled: the browser sends it like any
 * other input, so the server must not trust it.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Hidden".
 */
export type Hidden = FieldBase & {};
/**
 * Read-only text under a label, which writes nothing. The record carries its value under its
 * `name`: an attribute of the record, a state that the server computes from it, or a column of a
 * related record. It shows as text, or as a badge, a number in the viewer's locale and a timestamp
 * as a date, as a `TextColumn` does. A list shows its items, separated by
 * commas or one per line.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "TextEntry".
 */
export type TextEntry = EntryBase &
    TextFormat & {
        /**
         * The color of the icon. It defaults to the muted text's.
         */
        iconColor?: Color;
        /**
         * Where the icon sits: before the value by default, or after it.
         */
        iconPosition?: IconPosition;
        /**
         * The icons of the values, which win over `icon`: in the value's badge, or before a single value shown as text.
         */
        icons?: ValueIcon[];
    };
/**
 * A titled group of components, which the user can collapse when it is `collapsible`. Its
 * components are laid out in its own `columns`, or else like the form's.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Section".
 */
export type Section = Visibility & {
    /**
     * Whether the heading and the description sit beside the components, from the `3xl`
     * container size up, rather than above them.
     */
    aside?: boolean;
    /**
     * The fields, entries and layouts inside the section.
     */
    children: Component[];
    /**
     * Whether a collapsible section starts collapsed.
     */
    collapsed?: boolean;
    /**
     * Whether the user can collapse the section.
     */
    collapsible?: boolean;
    /**
     * Where the section sits in its parent's grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its parent's grid columns the section spans. It defaults to all of them.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its parent's grid that the section starts at.
     */
    columnStart?: ResponsiveCount;
    /**
     * The columns that the section lays its components out in. Without them, it lays them out in
     * its form's or infolist's.
     */
    columns?: ResponsiveCount;
    /**
     * Whether the section is drawn tighter, as one in a narrow column is.
     */
    compact?: boolean;
    /**
     * The text under the heading.
     */
    description?: string;
    /**
     * The actions under a form section's components.
     */
    footerActions?: SectionFooterAction[];
    /**
     * `false` when the section keeps the fixed width of an aside in its `Flex` row, rather than
     * taking the room that the row leaves.
     */
    grow?: boolean;
    /**
     * The actions in the section's header, beside its heading: a form section's form actions, or
     * those of an infolist section's record actions that the record offers the user.
     */
    headerActions?: SectionHeaderAction[];
    /**
     * The section's heading.
     */
    heading: string;
    /**
     * The icon before the heading.
     */
    icon?: Icon;
    /**
     * Whether the fields inside put their labels beside their inputs, unless a nested layout says
     * otherwise, from the `sm` container size up.
     */
    inlineLabel?: boolean;
    /**
     * The key of an infolist's lazy section, whose entries' states the View page loads as the prop
     * `lazyEntries.<key>` once the section becomes visible.
     */
    lazy?: string;
    /**
     * Whether the browser remembers that the user collapsed or expanded the section, for their next
     * visit.
     */
    persistCollapsed?: boolean;
    /**
     * Whether the section is drawn with less weight than the others, on the inset surface.
     */
    secondary?: boolean;
};
/**
 * Lays out components in as many columns as `columns` sets for the width of its container, and in
 * one column below the first size that sets them. Each component spans one column unless it sets its
 * `columnSpan`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Grid".
 */
export type Grid = Visibility & {
    /**
     * The fields and layouts inside the grid.
     */
    children: Component[];
    /**
     * Where the grid sits in its parent's grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its parent's grid columns the grid spans. It defaults to all of them.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its parent's grid that the grid starts at.
     */
    columnStart?: ResponsiveCount;
    /**
     * The columns that the grid lays its children out in.
     */
    columns: ResponsiveCount;
    /**
     * Whether the fields inside put their labels beside their inputs, unless a nested layout says
     * otherwise, from the `sm` container size up.
     */
    inlineLabel?: boolean;
};
/**
 * A choice among options shown as buttons, each with its own color and icon. On a list column it
 * chooses several.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ToggleButtons".
 */
export type ToggleButtons = FieldBase & {
    /**
     * Whether the options are `true` and `false`, which the renderer sends as booleans rather than
     * as the text of their values.
     */
    boolean?: boolean;
    /**
     * The color of a chosen option's button, keyed by the option's value. It defaults to `primary`.
     */
    colors?: {
        [k: string]: Color;
    };
    /**
     * How many columns the buttons are laid out in at each size of their container. Without any, they sit in a
     * row that wraps.
     */
    columns?: ResponsiveCount;
    /**
     * The values of the options whose buttons show but can't be pressed, which the server refuses
     * too.
     */
    disabledOptions?: string[];
    /**
     * Whether the buttons stretch to fill the field's width.
     */
    fullWidth?: boolean;
    /**
     * The order the buttons fill the columns in. It defaults to across, row by row.
     */
    gridDirection?: GridDirection;
    /**
     * Whether the buttons are joined into one control rather than spaced apart.
     */
    grouped?: boolean;
    /**
     * Whether the buttons show their icons alone, each named by its label and explained by its
     * tooltip.
     */
    hiddenButtonLabels?: boolean;
    /**
     * The icon on an option's button, keyed by the option's value.
     */
    icons?: {
        [k: string]: Icon;
    };
    /**
     * Whether the user chooses several options, which the renderer sends as a list of their values.
     */
    multiple?: boolean;
    /**
     * Whether the column takes `null`, which the renderer sends when no option is chosen.
     */
    nullable?: boolean;
    /**
     * The options, in the order they are shown. A `boolean` field without options offers `true`
     * and `false`, which the renderer labels with the catalog's `values.true` and `values.false`.
     */
    options?: SelectOption[];
    /**
     * The fields whose values the options depend on, which the renderer loads them for from the
     * field-options endpoint.
     */
    optionsFrom?: OptionsFrom;
    /**
     * The buttons' size. It defaults to a form control's, `md`.
     */
    size?: ActionSize;
    /**
     * The tooltip of an option's button, keyed by the option's value.
     */
    tooltips?: {
        [k: string]: string;
    };
};
/**
 * An input that collects tags, each typed and added on its own. The wire carries them as a list of
 * strings, which a text column stores joined by the `separator`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "TagsInput".
 */
export type TagsInput = FieldBase & {
    /**
     * The color of the tags' chips. It defaults to the neutral one.
     */
    color?: Color;
    /**
     * The text shown when no suggested tag matches, in place of the catalog's, while the input takes
     * no new tags.
     */
    emptyMessage?: string;
    /**
     * The most tags that may be added. The renderer stops taking more once they are.
     */
    maxItems?: number;
    /**
     * The fewest tags to add. An empty list falls short of it too.
     */
    minItems?: number;
    /**
     * Whether the user may reorder the tags, by dragging their chips or with the keyboard.
     */
    reorderable?: boolean;
    /**
     * How long, in milliseconds, the user's typing pauses before a search goes to the server.
     */
    searchDebounce?: number;
    /**
     * Whether the server finds more tags to suggest as the user types, from the field-options
     * endpoint's `?search=`. An option's value is the tag.
     */
    searchResults?: boolean;
    /**
     * The text that joins the tags in a text column. Typing or pasting it also adds the tags typed
     * so far. A list column has none.
     */
    separator?: string;
    /**
     * The keys that add the tag typed so far, besides Enter.
     */
    splitKeys?: SplitKey[];
    /**
     * Tags that the input offers as the user types. The user may add others too, unless
     * `withoutNewTags`.
     */
    suggestions?: string[];
    /**
     * Text shown before each tag in its chip, which the value doesn't hold.
     */
    tagPrefix?: string;
    /**
     * Text shown after each tag in its chip, which the value doesn't hold.
     */
    tagSuffix?: string;
    /**
     * Whether the user adds only the tags that the input suggests. Those that the record holds
     * stay.
     */
    withoutNewTags?: boolean;
    /**
     * Whether the handle alone moves a chip, without the buttons that move it back and forth.
     */
    withoutReorderingButtons?: boolean;
};
/**
 * An editor of pairs of text, one row per key. The wire carries them as a JSON object of strings, or as a
 * list of `[key, value]` pairs in their order where the field is `reorderable`. A value of another kind
 * is one that the record held already, which goes back as it came or as its text.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "KeyValue".
 */
export type KeyValue = FieldBase & {
    /**
     * The heading of the keys' column. The renderer's default is the catalog's.
     */
    keyLabel?: string;
    /**
     * Text shown in an empty key input.
     */
    keyPlaceholder?: string;
    /**
     * Whether the pairs keep the order that the user gives them, by dragging a row's handle or with the
     * keyboard, as a column that holds a list of pairs does. The value is then a list of `[key, value]`
     * pairs rather than an object.
     */
    reorderable?: boolean;
    /**
     * The heading of the values' column. The renderer's default is the catalog's.
     */
    valueLabel?: string;
    /**
     * Text shown in an empty value input.
     */
    valuePlaceholder?: string;
    /**
     * Prevents adding to the list.
     */
    withoutAdding?: boolean;
    /**
     * Prevents deleting from the list.
     */
    withoutDeleting?: boolean;
    /**
     * Locks the keys of existing rows.
     */
    withoutEditingKeys?: boolean;
    /**
     * Locks row values.
     */
    withoutEditingValues?: boolean;
    /**
     * Whether the handle alone moves a row, without the buttons that move it up and down.
     */
    withoutReorderingButtons?: boolean;
};
/**
 * A color input. The wire carries the color as CSS text in the picker's `format`: hex by default,
 * such as `#f59e0b`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ColorPicker".
 */
export type ColorPicker = FieldBase & {
    /**
     * Whether the color may be transparent, which a slider then sets.
     */
    alpha?: boolean;
    /**
     * How the color is written. It defaults to hex.
     */
    format?: ColorFormat;
    /**
     * Whether the column takes `null`, which an empty input then sends, and which a button clears
     * the color to.
     */
    nullable?: boolean;
    /**
     * Colors that the picker offers to choose at once, as CSS colors.
     */
    swatches?: string[];
};
/**
 * An input that picks one of the panel's icons by its drawing. The wire carries the icon's name, as
 * `Icon` spells it, and the field-options endpoint finds the icons.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "IconPicker".
 */
export type IconPicker = FieldBase & {
    /**
     * Whether the column takes `null`, which a button clears the icon to.
     */
    nullable?: boolean;
};
/**
 * A phone number input. The wire carries the number in E.164, as in `+842438260199`, and the text as typed
 * where it isn't a number, which the server refuses.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "PhoneInput".
 */
export type PhoneInput = FieldBase & {
    /**
     * What the browser may fill the input with. It defaults to `tel`.
     */
    autocomplete?: Autocomplete;
    /**
     * The ISO 3166-1 alpha-2 codes of the countries whose numbers the input takes, in the order that it offers
     * them. Without it, the input takes any country's.
     *
     * @minItems 1
     */
    countries?: [string, ...string[]];
    /**
     * The ISO 3166-1 alpha-2 code of the country that a number without a calling code belongs to.
     */
    defaultCountry?: string;
    /**
     * How the input shows a number. It defaults to `international`.
     */
    format?: PhoneFormat;
    /**
     * Whether the column takes `null`, which an empty input then sends.
     */
    nullable?: boolean;
};
/**
 * A time of day input: a time input of segments for the hours, the minutes and the seconds, a list
 * of the times its steps allow, or with `native`, the browser's own input. The wire carries the time
 * as `HH:MM:SS`, or `HH:MM` without seconds, which no time zone shifts. An empty input sends `null`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "TimePicker".
 */
export type TimePicker = FieldBase & {
    /**
     * The latest time the input accepts, as `HH:MM:SS`.
     */
    maxTime?: string;
    /**
     * The earliest time the input accepts, as `HH:MM:SS`.
     */
    minTime?: string;
    /**
     * The step of the minutes: the time's minute is a multiple of it, and the input lists only the
     * times it allows.
     */
    minutesStep?: number;
    /**
     * Whether the input is the browser's own time input.
     */
    native?: boolean;
    /**
     * Whether the input picks hours and minutes only, without seconds.
     */
    withoutSeconds?: boolean;
};
/**
 * A choice of several options shown as checkboxes, or of several records of a related model. The
 * wire carries the chosen options' values as a list.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "CheckboxList".
 */
export type CheckboxList = FieldBase & {
    /**
     * Whether the list offers to check or uncheck every option at once, and those of each group.
     */
    bulkToggleable?: boolean;
    /**
     * Whether each option is drawn as a card, with its icon beside its label and its description under it.
     */
    cards?: boolean;
    /**
     * How many columns the checkboxes are laid out in at each size of their container. One below the first.
     */
    columns?: ResponsiveCount;
    /**
     * The text shown under an option's label, keyed by the option's value.
     */
    descriptions?: {
        [k: string]: string;
    };
    /**
     * The values of the options that show but can't be checked, which the server refuses too.
     */
    disabledOptions?: string[];
    /**
     * The order the options fill the columns in. It defaults to across, row by row.
     */
    gridDirection?: GridDirection;
    /**
     * The icon on an option's card, keyed by the option's value.
     */
    icons?: {
        [k: string]: Icon;
    };
    /**
     * The most options that may be checked. The renderer stops offering more once they are.
     */
    maxItems?: number;
    /**
     * The fewest options to check. An empty list falls short of it too.
     */
    minItems?: number;
    /**
     * The options shown under a heading, after `options`, in the order they are shown.
     */
    optionGroups?: OptionGroup[];
    /**
     * The options, in the order they are shown, before those of the groups. A relationship's, and those
     * of `recordOptions` and `optionsFrom`, are loaded from the field-options endpoint instead.
     */
    options?: SelectOption[];
    /**
     * The fields whose values the options depend on, which the renderer loads them for from the
     * field-options endpoint.
     */
    optionsFrom?: OptionsFrom;
    /**
     * Whether the options are those of a related value, which the server decides for each record and
     * request: the field-options endpoint answers them as `CheckboxListOptions`, for the record that
     * `?record=` names, or for a new one without it.
     */
    recordOptions?: boolean;
    /**
     * The relationship whose related records are the options, when the field edits one.
     */
    relationship?: Relationship;
    /**
     * Whether a search box above the options shows only those whose label, description or heading holds
     * each word that is typed.
     */
    searchable?: boolean;
};
/**
 * A labelled group of components in a border, laid out in its own columns.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Fieldset".
 */
export type Fieldset = Visibility & {
    /**
     * The fields and layouts inside the fieldset.
     */
    children: Component[];
    /**
     * Where the fieldset sits in its parent's grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its parent's grid columns the fieldset spans. It defaults to all of them.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its parent's grid that the fieldset starts at.
     */
    columnStart?: ResponsiveCount;
    /**
     * The columns that the fieldset lays its children out in.
     */
    columns: ResponsiveCount;
    /**
     * Whether the fieldset has its border. Without it, the legend still heads its components.
     */
    contained?: boolean;
    /**
     * Whether the fields inside put their labels beside their inputs, unless a nested layout says
     * otherwise, from the `sm` container size up.
     */
    inlineLabel?: boolean;
    /**
     * The legend, on the border.
     */
    label: string;
    /**
     * The related record that the fieldset edits, whose fields its children are. The form holds their
     * values under the relationship's name, as an object.
     */
    relationship?: LayoutRelationship;
};
/**
 * Lays out components in its own columns, without any chrome: one unless `columns` sets more.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Group".
 */
export type Group = Visibility & {
    /**
     * The fields and layouts inside the group.
     */
    children: Component[];
    /**
     * Where the group sits in its parent's grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its parent's grid columns the group spans. It defaults to all of them.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its parent's grid that the group starts at.
     */
    columnStart?: ResponsiveCount;
    /**
     * The number of columns at each size of their container, one below the first size that sets them.
     */
    columns?: ResponsiveCount;
    /**
     * `false` when the group keeps the fixed width of an aside in its `Flex` row, rather than
     * taking the room that the row leaves.
     */
    grow?: boolean;
    /**
     * Whether the fields inside put their labels beside their inputs, unless a nested layout says
     * otherwise, from the `sm` container size up.
     */
    inlineLabel?: boolean;
    /**
     * The related record that the group edits, whose fields its children are. The form holds their
     * values under the relationship's name, as an object.
     */
    relationship?: LayoutRelationship;
};
/**
 * A notice among a form's components, such as a warning about what saving does, with actions of
 * its own. It writes nothing.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Callout".
 */
export type Callout = Visibility & {
    /**
     * The color of the notice. It defaults to the status's, or else to `gray`.
     */
    color?: Color;
    /**
     * Where the callout sits in its parent's grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its parent's grid columns the callout spans. It defaults to all of them.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its parent's grid that the callout starts at.
     */
    columnStart?: ResponsiveCount;
    /**
     * The form actions at the end of the heading's row, such as one that dismisses the notice.
     */
    controlActions?: FormAction[];
    /**
     * The text under the heading.
     */
    description?: string;
    /**
     * The form actions under the description.
     */
    footerActions?: FormAction[];
    /**
     * The callout's heading.
     */
    heading: string;
    /**
     * The icon beside the text. It defaults to the status's.
     */
    icon?: Icon;
    /**
     * What kind of notice it is, which gives it its color and icon, and which screen readers
     * announce before the heading.
     */
    status?: Status;
};
/**
 * Tabs that show one of their `Tab`s' components at a time, with the tabs listed above them, or
 * beside them when `vertical`. The page keeps the open tab's `key` in the `tab` query string, and
 * marks each tab whose fields have errors.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Tabs".
 */
export type Tabs = Visibility & {
    /**
     * The `key` of the tab that opens when the URL names none. It defaults to the first.
     */
    activeTab?: string;
    /**
     * The tabs: `Tab` components.
     */
    children: Component[];
    /**
     * Where the tabs sit in their parent's grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its parent's grid columns the tabs span. It defaults to all of them.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its parent's grid that the tabs start at.
     */
    columnStart?: ResponsiveCount;
    /**
     * Whether the tabs and their content sit in a box of their own.
     */
    contained?: boolean;
    /**
     * Whether the fields inside put their labels beside their inputs, unless a nested layout says
     * otherwise, from the `sm` container size up.
     */
    inlineLabel?: boolean;
    /**
     * Whether the browser remembers the tab that the user opened, which opens on their next visit
     * when the URL names none.
     */
    persistTab?: boolean;
    /**
     * Whether the tabs read down a list beside their content, rather than across above it. Below
     * the `md` container size they read across, in a strip that scrolls.
     */
    vertical?: boolean;
};
/**
 * One tab of `Tabs`, whose components are laid out in its own `columns`, or else like the
 * form's.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Tab".
 */
export type Tab = Visibility & {
    /**
     * The badge after the tab's text.
     */
    badge?: string;
    /**
     * The badge's color. It defaults to gray.
     */
    badgeColor?: Color;
    /**
     * The field whose number of items the badge after the tab's text shows, as the user changes
     * it.
     */
    badgeCount?: string;
    /**
     * The fields, entries and layouts of the tab.
     */
    children: Component[];
    /**
     * The columns that the tab lays its components out in. Without them, it lays them out in its
     * form's or infolist's.
     */
    columns?: ResponsiveCount;
    /**
     * The icon before the tab's text.
     */
    icon?: Icon;
    /**
     * The tab's value in the `tab` query string: the slug of its label.
     */
    key: string;
    /**
     * The tab's text.
     */
    label: string;
};
/**
 * A form filled in one `Step` at a time. The server validates each step's fields before the next
 * one opens, over the Precognition protocol on the form's own route, and the form submits on the
 * last step. The page keeps the open step's `key` in the `step` query string. On the View page,
 * and wherever the form is disabled, every step can be opened.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Wizard".
 */
export type Wizard = Visibility & {
    /**
     * The steps: `Step` components.
     */
    children: Component[];
    /**
     * Where the wizard sits in its parent's grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its parent's grid columns the wizard spans. It defaults to all of them.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its parent's grid that the wizard starts at.
     */
    columnStart?: ResponsiveCount;
    /**
     * The icon of a step that the user has completed. It defaults to a check.
     */
    completedIcon?: Icon;
    /**
     * The pages on which every step can be opened from the list of steps, without validating the
     * steps before it.
     */
    skippableOn?: Operation[];
    /**
     * The `key` of the step that opens when the URL names none. It defaults to the first.
     */
    startStep?: string;
    /**
     * The text of the button that submits the form on the last step, rather than the page's own.
     */
    submitLabel?: string;
};
/**
 * One step of a `Wizard`, whose components are laid out in its own `columns`, or else like the
 * form's. A step that its conditions hide is skipped.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Step".
 */
export type Step = Visibility & {
    /**
     * The fields and layouts of the step.
     */
    children: Component[];
    /**
     * The columns that the step lays its components out in. Without them, it lays them out in its
     * form's or infolist's.
     */
    columns?: ResponsiveCount;
    /**
     * The text under the step's name.
     */
    description?: string;
    /**
     * The icon of the step.
     */
    icon?: Icon;
    /**
     * The step's value in the `step` query string: the slug of its label.
     */
    key: string;
    /**
     * The step's name.
     */
    label: string;
};
/**
 * A drop zone that uploads files as they are chosen. Each upload answers an opaque token, which the
 * field submits in the file's place; a file the record already holds is submitted as its stored
 * path. The value is a path or a token, or `null`, or with `multiple`, a list of them.
 *
 * An image may pass through the browser before it uploads: turned upright by its EXIF orientation,
 * cropped by the user in the image editor or to `automaticallyCropTo`, and scaled down to
 * `automaticallyResizeToWidth`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FileUpload".
 */
export type FileUpload = FieldBase & {
    /**
     * The MIME types, such as `application/pdf` or `image/*`, or the extensions, such as `pdf`, that
     * the file picker offers. The server checks each upload's content against them.
     */
    acceptedFileTypes?: string[];
    /**
     * Whether new files join the end of a list rather than its start.
     */
    appendFiles?: boolean;
    /**
     * The shape that the browser crops an image to, about its middle, before it uploads.
     */
    automaticallyCropTo?: AspectRatio;
    /**
     * The width that the browser scales a wider image down to before it uploads, in pixels.
     */
    automaticallyResizeToWidth?: number;
    /**
     * Whether the field is a round portrait: one image, shown in a circle, which a square crop
     * fills.
     */
    avatar?: boolean;
    /**
     * Whether the image editor crops a circle, which leaves the image's corners transparent.
     */
    circleCropper?: boolean;
    /**
     * Whether each stored file offers a link that downloads it.
     */
    downloadable?: boolean;
    /**
     * The field of the form whose value holds the names that the files had on the user's
     * computer, by path, which the field shows and downloads them under.
     */
    fileNamesField?: string;
    /**
     * Whether the files are images, which the field previews.
     */
    image?: boolean;
    /**
     * The shape that an image must have.
     */
    imageAspectRatio?: AspectRatio;
    /**
     * The bounds of an image's width and height, in pixels.
     */
    imageDimensions?: ImageDimensions;
    /**
     * Whether the user crops, turns and flips an image before it uploads.
     */
    imageEditor?: boolean;
    /**
     * The shapes that the image editor offers, the first chosen at first. Empty, the crop is free,
     * unless the field has an `imageAspectRatio`, which the editor then keeps.
     */
    imageEditorAspectRatios?: AspectRatio[];
    /**
     * How many files a list holds at most.
     */
    maxFiles?: number;
    /**
     * How many files of the field upload at once at most; the others wait their turn.
     */
    maxParallelUploads?: number;
    /**
     * The largest file the field takes, in kilobytes of 1,024 bytes.
     */
    maxSize?: number;
    /**
     * How many files a list holds at least.
     */
    minFiles?: number;
    /**
     * The smallest file the field takes, in kilobytes of 1,024 bytes.
     */
    minSize?: number;
    /**
     * Whether the field holds a list of files.
     */
    multiple?: boolean;
    /**
     * Whether each stored file offers a button that opens it over the page, or downloads one that has no `viewer` in the page's `fileDetails`.
     */
    openable?: boolean;
    /**
     * How the files are laid out: a list, unless set.
     */
    panelLayout?: PanelLayout;
    /**
     * Whether the user may reorder the files of a list, by dragging them or with the keyboard.
     */
    reorderable?: boolean;
    /**
     * Whether the user can't remove a file once it is chosen, only replace one or add others.
     */
    withoutDeleting?: boolean;
    /**
     * Whether pasting a file into the drop zone leaves it alone, rather than uploading it.
     */
    withoutPasting?: boolean;
    /**
     * Whether the field shows its files by name alone, without an image's preview.
     */
    withoutPreviews?: boolean;
    /**
     * Whether the handle alone moves a file, without the buttons that move it up and down.
     */
    withoutReorderingButtons?: boolean;
};
/**
 * An entry that shows its value as an icon, as an `IconColumn` does: a check
 * or a cross for a `bool`, the icon that `icons` names for the value, or without `icons`, the icon that
 * the value itself names.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "IconEntry".
 */
export type IconEntry = EntryBase & {
    /**
     * Whether `true` shows `trueIcon` in `trueColor` and `false` shows `falseIcon` in `falseColor`.
     */
    boolean?: boolean;
    /**
     * The colors of the values, unless the entry is `boolean`.
     */
    colors?: ValueColor[];
    /**
     * The color of `false`. It defaults to gray.
     */
    falseColor?: Color;
    /**
     * The icon of `false`. It defaults to a cross.
     */
    falseIcon?: Icon;
    /**
     * Whether an icon shows alone, with its value's label on hover and focus.
     */
    iconOnly?: boolean;
    /**
     * The icons of the values, unless the entry is `boolean`.
     */
    icons?: ValueIcon[];
    /**
     * The words of the values, which show beside their icons, or with `iconOnly`, on hover and
     * focus of them. They also name the icons to assistive technology.
     */
    labels?: ValueLabel[];
    /**
     * The size of the icons. It defaults to large.
     */
    size?: IconSize;
    /**
     * The color of `true`. It defaults to success.
     */
    trueColor?: Color;
    /**
     * The icon of `true`. It defaults to a check.
     */
    trueIcon?: Icon;
    /**
     * Whether the icons of a list wrap onto more lines, rather than staying on one.
     */
    wrap?: boolean;
};
/**
 * An entry that shows a JSON object of text, or a list of `[key, value]` pairs in their order, as a table,
 * one row per pair.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "KeyValueEntry".
 */
export type KeyValueEntry = EntryBase & {
    /**
     * The heading of the keys' column. The renderer's default is the catalog's.
     */
    keyLabel?: string;
    /**
     * The heading of the values' column. The renderer's default is the catalog's.
     */
    valueLabel?: string;
};
/**
 * An entry that shows the image at its value's URL, or the images of a list of URLs, as an
 * `ImageColumn` does. Each image has `alt` as its text alternative, or is
 * `decorative` and has none. The value may be a list of `NamedImage`s, whose own names describe them.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ImageEntry".
 */
export type ImageEntry = EntryBase & {
    /**
     * The text alternative of each image.
     */
    alt?: string;
    /**
     * Whether the images are cropped to circles.
     */
    circular?: boolean;
    /**
     * Whether the images are decorative, with an empty `alt`, so assistive technology skips them.
     */
    decorative?: boolean;
    /**
     * The URL of the image shown for a missing value.
     */
    defaultUrl?: string;
    /**
     * The width of each image, in CSS pixels. It follows the image's own proportions by default.
     */
    imageWidth?: number;
    /**
     * How many images of a list show, followed by how many more there are.
     */
    limit?: number;
    /**
     * Whether an image opens over the page, where the user zooms it and goes on to the others. Each image that the server checked is a `FileDetails` in the value in place of its URL.
     */
    openable?: boolean;
    /**
     * How far each stacked image overlaps the one before it, in CSS pixels.
     */
    overlap?: number;
    /**
     * The width of the ring that sets stacked images apart, in CSS pixels.
     */
    ring?: number;
    /**
     * The height of each image, in CSS pixels. It defaults to 128.
     */
    size?: number;
    /**
     * Whether the images are cropped to squares.
     */
    square?: boolean;
    /**
     * Whether the images of a list overlap.
     */
    stacked?: boolean;
    /**
     * Whether the images of a list wrap onto more lines, rather than staying on one.
     */
    wrap?: boolean;
};
/**
 * An entry that repeats its `children`, entries and layouts of them, once for each item: each record
 * that a relation relates, or each item of a list column. The record carries, under its `name`, the
 * `EntryStates` of the children for each item, in order. With `table`, the
 * items are the rows of a table, whose cells are the children.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "RepeatableEntry".
 */
export type RepeatableEntry = EntryBase & {
    /**
     * The entries and layouts that each item shows.
     */
    children: Component[];
    /**
     * The columns that each item lays its children out in.
     */
    columns: ResponsiveCount;
    /**
     * `false` when the items show without the card around each of them.
     */
    contained?: boolean;
    /**
     * The columns that the items are laid out in. Without any, they stack.
     */
    grid?: ResponsiveCount;
    /**
     * The columns of the table that the items are the rows of, one for each child in order.
     * Without any, each item is a card of its own.
     */
    table?: RepeatableEntryColumn[];
};
/**
 * A rich text editor. Its value is HTML, or with `json`, TipTap's JSON document, or `null` when the
 * column takes it and the editor is empty. An image the user attaches uploads as a file upload's
 * does, and the editor submits its token as the image's `data-id` (the `id` attribute of a JSON
 * image node) until the save stores the file under a path.
 *
 * An image with a caption is a `<figure><img><figcaption>` (a `figure` node that holds an `image`
 * and a `figcaption` node of inline content). Neither element has an attribute, and an image without
 * a caption is stored alone. The caption is text of the content: the length limits count it, a search
 * of the column finds it, and it has a line of its own in the content's plain text. The image's `alt`
 * is none of that. The server cleans each element by itself, as
 * `conformance/vectors/rich-text-captions.json` has it, and a figure goes with its image.
 *
 * A custom block is a `<div data-type="customBlock" data-id="{id}" data-config="{json}">` (a
 * `customBlock` node with `id` and `config`), whose form and preview the server gives under the
 * field's URL; a mention is TipTap's `<span data-type="mention" data-id data-label>`; and a merge
 * tag is a `<span data-type="mergeTag" data-id="{name}">` (a `mergeTag` node with `id`).
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "RichEditor".
 */
export type RichEditor = FieldBase & {
    /**
     * Whether the users who may edit a record write the field together, as one Yjs document of
     * TipTap's collaboration extension, in the field `default` of the document. On a record's edit
     * page that has a presence channel, `halogen.{panel}.{resource}.{key}`, the editor syncs its
     * document at `{record}/fields/{name}/collaboration` (`CollaborationSync`,
     * `CollaborationUpdate`) and hears the others' updates (`CollaborationUpdated`) on the
     * private channel `halogen-collaboration.{panel}.{resource}.{key}.{name}`, where the carets
     * travel as `client-awareness` events of Yjs's awareness protocol, in base64, whose state's
     * `user` is the user's `PresenceMember`.
     */
    collaborative?: boolean;
    /**
     * The custom blocks that the user inserts, in the order the custom blocks tool lists them.
     */
    customBlocks?: RichEditorBlock[];
    /**
     * The names that the editor's TipTap extensions are registered under, which it loads from the registry.
     */
    extensions?: string[];
    /**
     * The MIME types of the images the user may attach. The server checks each upload's content.
     */
    fileAttachmentsAcceptedFileTypes: string[];
    /**
     * The largest image the user may attach, in kilobytes of 1,024 bytes.
     */
    fileAttachmentsMaxSize?: number;
    /**
     * The tools that show beside the cursor while it is in a node, by the node's TipTap name, such as
     * `table` or `paragraph`, in the order they apply.
     */
    floatingToolbars?: {
        [k: string]: RichEditorTool[];
    };
    /**
     * Whether the column holds TipTap's JSON document rather than HTML.
     */
    json?: boolean;
    /**
     * The URL schemes a link may take beside `http`, `https`, `mailto` and `tel`, such as `ftp`.
     */
    linkProtocols?: string[];
    /**
     * The editor's greatest height, a CSS length, past which its content scrolls.
     */
    maxHeight?: string;
    /**
     * The most characters that the content's text may have. A caption counts. The markup,
     * the images and the line ends don't, as `conformance/vectors/rich-text-lengths.json` has it.
     */
    maxLength?: number;
    /**
     * Whether the user mentions records by typing `@`, which the server searches at
     * `{resource}/fields/{name}/mentions?search=..`.
     */
    mentions?: boolean;
    /**
     * The merge tags that the user inserts by typing `{{` or from the merge tags tool, in order.
     */
    mergeTags?: MergeTag[];
    /**
     * The editor's least height, a CSS length, `10rem` unless set.
     */
    minHeight?: string;
    /**
     * The fewest characters that the content's text may have.
     */
    minLength?: number;
    /**
     * Whether the column takes `null`, which the renderer sends for an empty editor.
     */
    nullable?: boolean;
    /**
     * Whether the user resizes an image by its handles, which stores its width and height.
     */
    resizableImages?: boolean;
    /**
     * The colors that the text color tool offers, in order.
     */
    textColors?: TextColor[];
    /**
     * The toolbar's buttons and dropdowns, in groups. The tools that don't fit the toolbar's width
     * move into an overflow menu at its end.
     */
    toolbarButtons: RichEditorToolbarItem[][];
    /**
     * Whether the toolbar scrolls away with the content rather than staying at the top of the view
     * while the editor is in it.
     */
    withoutStickyToolbar?: boolean;
};
/**
 * A Markdown editor: a textarea with a toolbar that inserts Markdown, and a preview. Its value is
 * the Markdown as written, which the preview sanitizes when it renders it. An image that the user
 * attaches uploads as a file upload's does, and goes in as `![name](token)` until the save stores
 * the file and puts its public URL in the token's place.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "MarkdownEditor".
 */
export type MarkdownEditor = FieldBase & {
    /**
     * The MIME types of the images the user may attach. The server checks each upload's content.
     */
    fileAttachmentsAcceptedFileTypes?: string[];
    /**
     * The largest image the user may attach, in kilobytes of 1,024 bytes.
     */
    fileAttachmentsMaxSize?: number;
    /**
     * The editor's greatest height, a CSS length, past which its text scrolls.
     */
    maxHeight?: string;
    /**
     * The most characters the value may have.
     */
    maxLength?: number;
    /**
     * The editor's least height, a CSS length, `10rem` unless set.
     */
    minHeight?: string;
    /**
     * The fewest characters the value may have.
     */
    minLength?: number;
    /**
     * Whether the column takes `null`, which the renderer sends for an empty editor.
     */
    nullable?: boolean;
    /**
     * The toolbar's buttons, in groups.
     */
    toolbarButtons: MarkdownEditorTool[][];
};
/**
 * A list of items that each fill the form of its `children`, laid out in its `columns`. The value
 * is a JSON array of objects, each the values of an item's fields by name, and an item's errors
 * are keyed by its path, such as `members.0.name`. The items show as cards, one under another or
 * in its `grid`, as the rows of its `table`, or, `simple`, as their one field each.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Repeater".
 */
export type Repeater = FieldBase & {
    /**
     * The label of the button that adds an item. The renderer's default is the catalog's.
     */
    addActionLabel?: string;
    /**
     * Whether a button between two items adds one there.
     */
    addBetween?: boolean;
    /**
     * The fields and layouts of each item.
     */
    children: Component[];
    /**
     * Whether the user may add a copy of an item after it.
     */
    cloneable?: boolean;
    /**
     * Whether collapsible items start collapsed.
     */
    collapsed?: boolean;
    /**
     * Whether the user can collapse each item.
     */
    collapsible?: boolean;
    /**
     * The columns that each item lays its children out in.
     */
    columns: ResponsiveCount;
    /**
     * Whether the items take less room: tighter cards, or a table's tighter cells.
     */
    compact?: boolean;
    /**
     * How many items a form without a value starts with, when more than `min_items`.
     */
    defaultItems?: number;
    /**
     * The actions on each item beside its own buttons, which the browser runs on the item's values.
     */
    extraItemActions?: FormAction[];
    /**
     * The columns that the cards of the items are laid out in, one under another when unset.
     */
    grid?: ResponsiveCount;
    /**
     * The field of each item whose value labels the item.
     */
    itemLabel?: string;
    /**
     * Whether each item's heading starts with its position in the list.
     */
    itemNumbers?: boolean;
    /**
     * The most items the list takes, past which it can't add one. As every limit of a list, zero takes none.
     */
    maxItems?: number;
    /**
     * The fewest items the list takes, which a form without a value starts with.
     */
    minItems?: number;
    /**
     * Whether deleting an item asks the user to confirm first.
     */
    requiresDeleteConfirmation?: boolean;
    /**
     * Whether each item shows its one field alone, without a card or a heading.
     */
    simple?: boolean;
    /**
     * The columns of the table whose rows are the items, each heading the cell of the component
     * of `children` in the same place. Empty for cards.
     */
    table?: RepeaterColumn[];
    /**
     * Prevents adding to the list.
     */
    withoutAdding?: boolean;
    /**
     * Prevents deleting from the list.
     */
    withoutDeleting?: boolean;
    /**
     * Keeps the list in its original order.
     */
    withoutReordering?: boolean;
    /**
     * Whether the handle alone moves an item, without the buttons that move it up and down.
     */
    withoutReorderingButtons?: boolean;
};
/**
 * A range of dates, or of dates and times, that one calendar picks from its start to its end: one
 * control over two fields, the two `DateTimePicker`s of its `children`, each
 * of which writes its own column as a picker does. Its fields carry its conditions too, so that a
 * range it hides submits neither of them.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "DateRangePicker".
 */
export type DateRangePicker = Visibility & {
    /**
     * The picker of the start, then the picker of the end.
     */
    children: Component[];
    /**
     * Where the range sits in its parent's grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its parent's grid columns the range spans.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its parent's grid that the range starts at.
     */
    columnStart?: ResponsiveCount;
    /**
     * Text shown under the inputs.
     */
    helperText?: string;
    /**
     * Whether the label is only read out to screen readers.
     */
    hiddenLabel?: boolean;
    /**
     * The label of the range, which names its group of inputs.
     */
    label: string;
};
/**
 * A slider over a number, or with `range`, over a pair of numbers from a low end to a high end,
 * whose thumbs move from `minValue` to `maxValue` by `step`. The wire carries the number, or the pair
 * as a JSON array.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Slider".
 */
export type Slider = FieldBase & {
    /**
     * The highest value.
     */
    maxValue: number;
    /**
     * The lowest value.
     */
    minValue: number;
    /**
     * Whether the column takes `null`, which a slider never sends, so that an empty value shows the
     * thumbs at the lowest value.
     */
    nullable?: boolean;
    /**
     * Whether the value is a pair, a low end and a high end, each with a thumb of its own.
     */
    range?: boolean;
    /**
     * The amount each move adds or takes away: the value is `minValue` plus a multiple of it.
     */
    step?: number;
};
/**
 * An editor of code, which highlights its `language` and keeps the text as written. The wire carries
 * the text, which the server parses into the column's JSON on a JSON column.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "CodeEditor".
 */
export type CodeEditor = FieldBase & {
    /**
     * The language that the editor highlights, or none for plain text.
     */
    language?: Language;
    /**
     * Whether the column takes `null`, which the renderer sends for an empty editor.
     */
    nullable?: boolean;
};
/**
 * Lays out its components in a row once its container is `from` wide, and under one another below it.
 * In the row, a component whose `grow` is `false` keeps the fixed width of an aside, and the others
 * share the room that is left, as a main column and a sidebar do.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Flex".
 */
export type Flex = Visibility & {
    /**
     * The components of the row, in order.
     */
    children: Component[];
    /**
     * Where the row sits in its parent's grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its parent's grid columns the row spans. It defaults to all of them.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its parent's grid that the row starts at.
     */
    columnStart?: ResponsiveCount;
    /**
     * The size of its container from which the components sit in a row. Without it, they always do.
     */
    from?: ContainerSize;
};
/**
 * Fields fused into one control under one label, such as a postal code and a city: they sit side
 * by side in one box on one row of its `columns`, each named by its own label for assistive
 * technology alone, and their errors show under the box together. Where one row can't hold them,
 * they stack as separate fields.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FusedGroup".
 */
export type FusedGroup = Visibility & {
    /**
     * The fused fields.
     */
    children: Component[];
    /**
     * Where the group sits in its parent's grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its parent's grid columns the group spans. It defaults to all of them.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its parent's grid that the group starts at.
     */
    columnStart?: ResponsiveCount;
    /**
     * The columns of the fields' row. A count travels in its container steps, as a grid's does, and
     * the row keeps the widest of them at every size, since a fused control never steps down.
     * Without them, each field takes a column of the row.
     */
    columns?: ResponsiveCount;
    /**
     * Text shown under the box.
     */
    helperText?: string;
    /**
     * HTML shown under the box in place of `helperText`, which the server rendered from Markdown
     * and sanitized.
     */
    helperTextHtml?: string;
    /**
     * A short note under the label.
     */
    hint?: string;
    /**
     * HTML under the label in place of `hint`, which the server rendered from Markdown and
     * sanitized.
     */
    hintHtml?: string;
    /**
     * The label of the fused fields.
     */
    label: string;
};
/**
 * A placeholder among a form's or an infolist's components for something that has nothing to show
 * yet, with an icon, a heading and a description. It writes nothing.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "EmptyState".
 */
export type EmptyState = Visibility & {
    /**
     * Where the placeholder sits in its parent's grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its parent's grid columns the placeholder spans. It defaults to all of them.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its parent's grid that the placeholder starts at.
     */
    columnStart?: ResponsiveCount;
    /**
     * The text under the heading, such as what to do next.
     */
    description?: string;
    /**
     * What has nothing to show, as in "No sponsors yet".
     */
    heading: string;
    /**
     * The icon above the heading.
     */
    icon?: Icon;
};
/**
 * A line of text among a form's components, which writes nothing.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "TextPrime".
 */
export type TextPrime = Visibility & {
    /**
     * The text's color. It defaults to the muted text's.
     */
    color?: Color;
    /**
     * Where the text sits in its parent's grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its parent's grid columns the text spans. It defaults to all of them.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its parent's grid that the text starts at.
     */
    columnStart?: ResponsiveCount;
    /**
     * The words.
     */
    content: string;
};
/**
 * An icon among a form's components, which writes nothing. With a `label`, assistive technology
 * reads it and a tooltip shows it; without one, it is decorative.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "IconPrime".
 */
export type IconPrime = Visibility & {
    /**
     * The icon's color. It defaults to the muted text's.
     */
    color?: Color;
    /**
     * Where the icon sits in its parent's grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its parent's grid columns the icon spans. It defaults to all of them.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its parent's grid that the icon starts at.
     */
    columnStart?: ResponsiveCount;
    /**
     * The icon.
     */
    icon: Icon;
    /**
     * What the icon says, for assistive technology and in a tooltip.
     */
    label?: string;
};
/**
 * An image among a form's components, which writes nothing: one with its text alternative, or a
 * decorative one, which assistive technology skips.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ImagePrime".
 */
export type ImagePrime = Visibility & {
    /**
     * The image's text alternative. A decorative image has none.
     */
    alt?: string;
    /**
     * Where the image sits in its parent's grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its parent's grid columns the image spans. It defaults to all of them.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its parent's grid that the image starts at.
     */
    columnStart?: ResponsiveCount;
    /**
     * The image's height in CSS pixels. Without it, the image keeps its proportions.
     */
    imageHeight?: number;
    /**
     * The image's width in CSS pixels. Without it, the image fills its column.
     */
    imageWidth?: number;
    /**
     * The image's URL.
     */
    url: string;
};
/**
 * A bulleted list of lines among a form's components, which writes nothing.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "UnorderedList".
 */
export type UnorderedList = Visibility & {
    /**
     * Where the list sits in its parent's grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its parent's grid columns the list spans. It defaults to all of them.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its parent's grid that the list starts at.
     */
    columnStart?: ResponsiveCount;
    /**
     * The lines, in order.
     */
    items: string[];
};
/**
 * A choice of a record of a related model whose records nest, such as a category under its parent,
 * shown as a tree. The field-options endpoint serves every option with the `parent` it sits under.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "TreeSelect".
 */
export type TreeSelect = FieldBase & {
    /**
     * Whether every branch starts expanded, rather than only those above the chosen record.
     */
    expanded?: boolean;
    /**
     * Whether the column takes `null`, which the renderer sends when the choice is cleared.
     */
    nullable?: boolean;
    /**
     * The relationship whose related records are the tree's items.
     */
    relationship: Relationship;
};
/**
 * An entry that shows its value, a CSS color such as `#2563eb`, as a swatch named by the color, as a
 * `ColorColumn` does. A list shows a swatch per color.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ColorEntry".
 */
export type ColorEntry = EntryBase & {
    /**
     * Whether a button copies the color to the clipboard.
     */
    copyable?: boolean;
    /**
     * Whether the swatches of a list wrap onto more lines, rather than staying on one.
     */
    wrap?: boolean;
};
/**
 * An entry that shows its value as code, highlighted in its `language`, in the panel's monospace
 * font. A JSON value that isn't text shows indented.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "CodeEntry".
 */
export type CodeEntry = EntryBase & {
    /**
     * Whether a button copies the code to the clipboard.
     */
    copyable?: boolean;
    /**
     * The language that the code is highlighted as, or none for plain text.
     */
    language?: Language;
};
/**
 * A one-time code of digits, one box per digit, which takes a pasted or autofilled code whole: a
 * sign-in code from an authenticator app or an email.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "OneTimeCodeInput".
 */
export type OneTimeCodeInput = FieldBase & {
    /**
     * How many digits the code has, one box each.
     */
    length: number;
    /**
     * Whether the column takes `null`, which the renderer sends for an empty input.
     */
    nullable?: boolean;
    /**
     * Whether the form submits once every digit is in, as a sign-in challenge does.
     */
    submitOnCompletion?: boolean;
};
/**
 * An entry that shows a number as a `ProgressColumn` does.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ProgressEntry".
 */
export type ProgressEntry = EntryBase & {
    /**
     * The color of the bar, or with `thresholds`, of the bar below the lowest. Without either, the bar
     * is `primary`, and `success` once it is full.
     */
    color?: Color;
    /**
     * The value that fills the bar, when every record has the same. A maximum of the record's own arrives in its
     * `$maxValues`, which wins. Without a maximum above zero, the entry shows its value and no bar.
     */
    maxValue?: number;
    /**
     * The colors of the bar from a share of its maximum up, where the highest that the value reaches
     * wins.
     */
    thresholds?: ProgressThreshold[];
};
/**
 * An entry that draws the record's values, an array of numbers, as a `SparklineColumn` does.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "SparklineEntry".
 */
export type SparklineEntry = EntryBase & {
    /**
     * The color of the line, `primary` unless set.
     */
    color?: Color;
};
/**
 * An entry that lists the files whose paths its value holds, each with its name, type and size. The value is a list of `FileDetails`. A file with a `viewer` opens over the page, and any other downloads.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FileEntry".
 */
export type FileEntry = EntryBase;
/**
 * A filter that Halogen ships, with typed props. The renderer tells built-ins apart by their
 * `component`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "BuiltinFilter".
 */
export type BuiltinFilter =
    | ({
          component: 'TernaryFilter';
      } & TernaryFilter)
    | ({
          component: 'TrashedFilter';
      } & TrashedFilter)
    | ({
          component: 'SelectFilter';
      } & SelectFilter)
    | ({
          component: 'QueryFilter';
      } & QueryFilter)
    | ({
          component: 'QueryBuilder';
      } & QueryBuilder)
    | ({
          component: 'DateFilter';
      } & DateFilter);
/**
 * A filter of three choices: the records whose column is true, or holds a value, those whose column
 * is false, or holds none, and all of them, `filter[name]=1`, `0` or nothing.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "TernaryFilter".
 */
export type TernaryFilter = FilterBase & {
    /**
     * The choice that the list keeps while its query string sets none of the table's filters,
     * `1` for true and `0` for false.
     */
    default?: '1' | '0';
    /**
     * The label of the choice that keeps the false records. It defaults to "No".
     */
    falseLabel?: string;
    /**
     * The label of the choice that keeps every record. It defaults to "All".
     */
    placeholder?: string;
    /**
     * The label of the choice that keeps the true records. It defaults to "Yes".
     */
    trueLabel?: string;
};
/**
 * The filter of a soft-deleting resource's trash: the list without its deleted records, with them,
 * `filter[name]=1`, or only them, `0`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "TrashedFilter".
 */
export type TrashedFilter = FilterBase & {};
/**
 * A filter of the records whose column holds the chosen option, or one of the chosen options, or
 * that relate the chosen record, or that the server's query keeps for them, `filter[name]=value` or
 * `filter[name][]=value`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "SelectFilter".
 */
export type SelectFilter = FilterBase & {
    /**
     * The option that the list keeps while its query string sets none of the table's filters, or a
     * `multiple` filter's options.
     */
    default?: string | string[];
    /**
     * Whether the filter offers a choice that keeps the records without a value, `filter[name]=__empty`.
     */
    emptyOption?: boolean;
    /**
     * The label of the choice that `emptyOption` adds. It defaults to "None".
     */
    emptyOptionLabel?: string;
    /**
     * Whether the user chooses several options, which keep the records that hold one of them.
     */
    multiple?: boolean;
    /**
     * The options, labels keyed by value, in the order the filter shows them. A relationship filter
     * without them searches the related records as the user types.
     */
    options?: {
        [k: string]: string;
    };
    /**
     * The text of the filter's select while it keeps every record.
     */
    placeholder?: string;
    /**
     * Whether a relationship filter's first options load with the list, rather than as the user
     * types.
     */
    preload?: boolean;
    /**
     * The belongs-to relationship whose related record the filter chooses.
     */
    relationship?: FilterRelationship;
    /**
     * Whether the server finds the options as the user types, from the filter-options endpoint's
     * `?search=`, and labels the chosen ones from its `?values[]=`, rather than the filter holding
     * them.
     */
    searchResults?: boolean;
    /**
     * Whether the user types to narrow the options.
     */
    searchable?: boolean;
};
/**
 * A filter of a query of its own: a checkbox, or a toggle, that keeps the records of its query while
 * `filter[name]=1`, or with `form`, the values of a form of its own, `filter[name][field]=value`,
 * which its fields' rules validate.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "QueryFilter".
 */
export type QueryFilter = FilterBase & {
    /**
     * Whether the filter is on while the list's query string sets none of the table's filters.
     */
    default?: '1';
    /**
     * The form whose values the filter takes, in place of a checkbox.
     */
    form?: Form;
    /**
     * Whether the filter shows a toggle rather than a checkbox.
     */
    toggle?: boolean;
};
/**
 * A filter of the records that a tree of rules keeps, each over one of its constraints.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "QueryBuilder".
 */
export type QueryBuilder = FilterBase & QueryBuilderProps;
/**
 * A filter of the records whose date or instant column falls in a range of days,
 * `filter[name]=from..until`, either end of which may be open, or with `time`, of minutes. The name
 * of a `DateRange` stands for its days, `filter[name]=last_7_days`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "DateFilter".
 */
export type DateFilter = FilterBase & {
    /**
     * The range that the list keeps while its query string sets none of the table's filters.
     */
    default?: DateRange;
    /**
     * Whether either end takes a time of day, to the minute, beside its day.
     */
    time?: boolean;
};
/**
 * The place a column takes on a record's card, which shows the few values that tell records apart,
 * so that a phone shows five to seven of them at once.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "CardRole".
 */
export type CardRole = 'title' | 'description' | 'badge' | 'meta' | 'image';
/**
 * The kind of a `ChartWidget`'s chart.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ChartType".
 */
export type ChartType = 'line' | 'bar' | 'area' | 'pie' | 'doughnut' | 'radar' | 'polarArea' | 'scatter' | 'bubble';
/**
 * The standard that a code comes from. The renderer writes the code's name in the viewer's language.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "CodeKind".
 */
export type CodeKind = 'timeZone' | 'country' | 'currency' | 'language';
/**
 * A color from the panel's palette, as Filament names them, or one that the panel registers, as
 * `custom:<name>` with a kebab-case name. The renderer maps each one to a theme color that works in
 * light and dark mode.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Color".
 */
export type Color = 'primary' | 'gray' | 'success' | 'warning' | 'danger' | 'info' | `custom:${string}`;
/**
 * How a color picker writes its color: as CSS text in one of these notations.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ColorFormat".
 */
export type ColorFormat = 'hex' | 'rgb' | 'hsl' | 'oklch';
/**
 * A table column: a built-in, by its `component`, a host's column, or a plugin's column, the open branch.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Column".
 */
export type Column = BuiltinColumn | CustomColumn | OpenColumn;
/**
 * A table column whose cells a component of the host's asset module renders, as `CustomField`
 * is a field.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "CustomColumn".
 */
export type CustomColumn = ColumnBase & {
    /**
     * The name that the host's asset module registers the component under.
     */
    component: string;
    /**
     * Always `column`.
     */
    custom: 'column';
    /**
     * The record's attribute whose value shows below each cell's, smaller and muted.
     */
    description?: string;
    /**
     * Whether the value is one that the server loads apart from the record, which the cell shows a
     * placeholder for until the page's `lazyStates` holds it, and then hands the component.
     */
    lazy?: boolean;
    /**
     * The host's own props, as the component's `<name>.schema.json` describes them: an extension point that the plugin conformance check validates.
     */
    props: unknown;
    /**
     * The text shown on hover or focus of each cell.
     */
    tooltip?: string;
};
/**
 * A part of a table's columns layout, which lays each record out as a card of its columns rather
 * than as a row of cells: a column, or a layout of parts, as Filament's `Split`, `Stack` and `Panel`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ColumnLayout".
 */
export type ColumnLayout =
    | {
          /**
           * The column's name, as the table's `columns` hold it.
           */
          name: string;
          type: 'column';
      }
    | {
          /**
           * The parts, in order.
           */
          components: ColumnLayout[];
          /**
           * The size of their container from which the parts sit side by side. Without one, they always do.
           */
          from?: ContainerSize;
          type: 'split';
      }
    | {
          /**
           * How the parts align across the stack. It defaults to the start.
           */
          alignment?: Alignment;
          /**
           * The parts, in order.
           */
          components: ColumnLayout[];
          type: 'stack';
      }
    | {
          /**
           * Whether a collapsible panel starts collapsed.
           */
          collapsed?: boolean;
          /**
           * Whether a button collapses and expands the panel.
           */
          collapsible?: boolean;
          /**
           * The parts, in order.
           */
          components: ColumnLayout[];
          type: 'panel';
      };
/**
 * How many grid columns a component spans: a number, or `"full"` for every column.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ColumnSpan".
 */
export type ColumnSpan = number | 'full';
/**
 * A form's or an infolist's component, such as a field, an entry or a layout: a built-in, by its `component`, a host's field, entry or layout, or a plugin's component, the open branch.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Component".
 */
export type Component = BuiltinComponent | CustomField | CustomEntry | CustomLayout | OpenComponent;
/**
 * A form field that a component of the host's asset module renders, by the name it registers,
 * with the field's props and the host's own, typed by the field's `Props`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "CustomField".
 */
export type CustomField = FieldBase & {
    /**
     * The name that the host's asset module registers the component under.
     */
    component: string;
    /**
     * Always `field`.
     */
    custom: 'field';
    /**
     * The host's own props, as the component's `<name>.schema.json` describes them: an extension point that the plugin conformance check validates.
     */
    props: unknown;
    /**
     * The checks of the files that the field uploads through the panel's upload route, with the `upload`
     * that the renderer hands its component. None for a field that uploads none.
     */
    upload?: CustomFieldUpload;
};
/**
 * An entry that a component of the host's asset module renders, as `CustomField` is a field.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "CustomEntry".
 */
export type CustomEntry = EntryBase & {
    /**
     * The name that the host's asset module registers the component under.
     */
    component: string;
    /**
     * Always `entry`.
     */
    custom: 'entry';
    /**
     * The host's own props, as the component's `<name>.schema.json` describes them: an extension point that the plugin conformance check validates.
     */
    props: unknown;
};
/**
 * A layout that a component of the host's asset module renders around its children, each of which
 * the panel draws in a slot that the component places, as `CustomField` is a field.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "CustomLayout".
 */
export type CustomLayout = Visibility & {
    /**
     * The fields, entries and layouts inside it, one slot each.
     */
    children: Component[];
    /**
     * Where the layout sits in its parent's grid's order: before the others below zero, after them
     * above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its parent's grid columns the layout spans. It defaults to all of them.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its parent's grid that the layout starts at.
     */
    columnStart?: ResponsiveCount;
    /**
     * The name that the host's asset module registers the component under.
     */
    component: string;
    /**
     * Always `layout`.
     */
    custom: 'layout';
    /**
     * The host's own props, as the component's `<name>.schema.json` describes them: an extension point that the plugin conformance check validates.
     */
    props: unknown;
};
/**
 * One of Tailwind's container sizes, from which a `Responsive` value holds in the space that the
 * component's container gives it, whatever the window's width: a section in a modal and the same
 * section on a page each lay out by their own width.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ContainerSize".
 */
export type ContainerSize = 'xs' | 'sm' | 'md' | 'lg' | 'xl' | '2xl' | '3xl' | '4xl' | '5xl' | '6xl' | '7xl';
/**
 * How a line or an area joins its values.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Curve".
 */
export type Curve = 'linear' | 'smooth' | 'step';
/**
 * What a component that the host renders is: a field, an entry, a column, a filter or a layout. The
 * renderer tells a host's field, which the form store holds a value of, from its entry, which shows
 * the record's, and from its layout, which holds other components.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Custom".
 */
export type Custom = 'field' | 'entry' | 'column' | 'filter' | 'layout';
/**
 * How a `TextColumn` or a `TextEntry` shows a timestamp, a date or a time of day.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "DateFormat".
 */
export type DateFormat = 'date' | 'dateTime' | 'time' | 'since';
/**
 * A range of days by its name, which moves with the calendar: the server works out its days on
 * each request, in the time zone that the page shows its dates in.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "DateRange".
 */
export type DateRange =
    | 'today'
    | 'yesterday'
    | 'last_7_days'
    | 'last_30_days'
    | 'next_7_days'
    | 'next_30_days'
    | 'this_week'
    | 'last_week'
    | 'this_month'
    | 'last_month'
    | 'this_quarter'
    | 'last_quarter'
    | 'this_year'
    | 'before_today'
    | 'after_today';
/**
 * How long a date or a time is written in the viewer's locale, as the `dateStyle` and `timeStyle`
 * of the browser's `Intl.DateTimeFormat` write it.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "DateStyle".
 */
export type DateStyle = 'short' | 'medium' | 'long' | 'full';
/**
 * How a field's value follows another's, in the browser.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Derive".
 */
export type Derive =
    | 'slug'
    | 'copy'
    | 'lowercase'
    | 'uppercase'
    | 'trim'
    | {
          template: string;
      };
/**
 * Where a dropdown menu opens beside its trigger: on a side, and aligned with the trigger's start,
 * center or end, as in `bottom-end`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "DropdownPlacement".
 */
export type DropdownPlacement =
    | 'top'
    | 'top-start'
    | 'top-end'
    | 'bottom'
    | 'bottom-start'
    | 'bottom-end'
    | 'left'
    | 'left-start'
    | 'left-end'
    | 'right'
    | 'right-start'
    | 'right-end';
/**
 * The ID of a kind of file that an export writes, in kebab case: `csv`, a CSV file, and `xlsx`, an Excel
 * workbook, which the renderer names, or a host's or a plugin's own, which `formatLabels` names.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ExportFormat".
 */
export type ExportFormat = string;
/**
 * A condition on a form's live values, for the `visibleWhen`, `hiddenWhen`, `requiredWhen` and
 * `disabledWhen` props of a field. The browser evaluates it as the user edits the form, and the
 * server evaluates it again on the submitted values.
 *
 * The values are the ones the form submits, so a field that submits nothing, because it is hidden
 * or disabled, reads as `null`, and so does a name that is not a field. Every evaluator must agree
 * with the cases in `conformance/vectors/expr-cases.json`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Expr".
 */
export type Expr =
    | {
          /**
           * The name of the field whose value it reads.
           */
          field: string;
          op: 'isTrue';
      }
    | {
          /**
           * The name of the field whose value it reads.
           */
          field: string;
          op: 'eq';
          /**
           * The value it compares with.
           */
          value: unknown;
      }
    | {
          /**
           * The name of the field whose value it reads.
           */
          field: string;
          op: 'isIn';
          /**
           * The values it compares with.
           */
          values: unknown[];
      }
    | {
          /**
           * The name of the field whose value it reads.
           */
          field: string;
          op: 'filled';
      }
    | {
          /**
           * The name of the field whose value it reads.
           */
          field: string;
          op: 'gt';
          /**
           * What it compares with.
           */
          than: Operand;
      }
    | {
          /**
           * The name of the field whose value it reads.
           */
          field: string;
          op: 'gte';
          /**
           * What it compares with.
           */
          than: Operand;
      }
    | {
          /**
           * The name of the field whose value it reads.
           */
          field: string;
          op: 'lt';
          /**
           * What it compares with.
           */
          than: Operand;
      }
    | {
          /**
           * The name of the field whose value it reads.
           */
          field: string;
          op: 'lte';
          /**
           * What it compares with.
           */
          than: Operand;
      }
    | {
          /**
           * The name of the field whose value it reads.
           */
          field: string;
          op: 'contains';
          /**
           * The text it looks for.
           */
          value: string;
      }
    | {
          /**
           * The name of the field whose value it reads.
           */
          field: string;
          op: 'startsWith';
          /**
           * The text it starts with.
           */
          value: string;
      }
    | {
          /**
           * The number of items that the list must exceed.
           */
          count: number;
          /**
           * The name of the field whose value it reads.
           */
          field: string;
          op: 'countGt';
      }
    | {
          /**
           * The conditions.
           */
          exprs: Expr[];
          op: 'and';
      }
    | {
          /**
           * The conditions.
           */
          exprs: Expr[];
          op: 'or';
      }
    | {
          /**
           * The condition.
           */
          expr: Expr;
          op: 'not';
      };
/**
 * What a field shows in one of its slots: after its label, or under its input.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FieldSlot".
 */
export type FieldSlot =
    | {
          /**
           * The color of the text and its icon.
           */
          color?: Color;
          /**
           * HTML in place of `text`, which the server rendered from Markdown and sanitized.
           */
          html?: string;
          /**
           * The icon before the text.
           */
          icon?: Icon;
          /**
           * The text.
           */
          text?: string;
          type: 'text';
      }
    | {
          type: 'characterCount';
      };
/**
 * A table filter, read from `filter[name]=value`: a built-in, by its `component`, a host's filter, or a
 * plugin's filter, the open branch.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Filter".
 */
export type Filter = BuiltinFilter | CustomFilter | OpenFilter;
/**
 * A part of a table's filters form, which lays out the filters it names.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FiltersFormComponent".
 */
export type FiltersFormComponent =
    | ({
          kind: 'grid';
      } & FiltersFormGrid)
    | ({
          kind: 'section';
      } & FiltersFormSection);
/**
 * Where a table shows its filters, under Filament's names. Where the table's container is too
 * narrow for a layout beside or above the records, the layout becomes the Filters button, while the
 * active filters' chips stay above the list.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FiltersLayout".
 */
export type FiltersLayout =
    | 'dropdown'
    | 'modal'
    | 'aboveContent'
    | 'aboveContentCollapsible'
    | 'belowContent'
    | 'beforeContent'
    | 'afterContent'
    | 'beforeContentCollapsible'
    | 'afterContentCollapsible';
/**
 * The font of a `TextColumn`'s text, one of the panel's three.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FontFamily".
 */
export type FontFamily = 'sans' | 'serif' | 'mono';
/**
 * The weight of a `TextColumn`'s text.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FontWeight".
 */
export type FontWeight =
    'thin' | 'extralight' | 'light' | 'normal' | 'medium' | 'semibold' | 'bold' | 'extrabold' | 'black';
/**
 * An action that a form shows beside a field or among its components. Without a `transform`, it runs
 * on the server at `{form}/form-actions/{name}` with the form's state as the browser holds it and what
 * its modal collected as `input`, and answers with what it changed. With one, the browser runs the
 * transform alone, without a request.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FormAction".
 */
export type FormAction = Action & {
    /**
     * What the action does in the browser alone.
     */
    transform?: FormTransform;
};
/**
 * What a form action that ran on the server answers: what it changed in the form, which the form
 * merges as a live field's patch, and the toast it shows and the page it leads to, if any.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FormActionResult".
 */
export type FormActionResult = FormStatePatch & {
    /**
     * The toast to show.
     */
    notification?: Notification;
    /**
     * The page to go to, which the form leaves as an unsaved form is left.
     */
    redirect?: string;
};
/**
 * What an action that runs in the browser alone does with the form's state.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FormTransform".
 */
export type FormTransform =
    | {
          /**
           * The field whose value the action sets.
           */
          field: string;
          /**
           * The field whose value the action reads.
           */
          from: string;
          type: 'set';
          /**
           * How the value of `from` becomes the field's.
           */
          using: Derive;
      }
    | {
          /**
           * The field whose value the action copies.
           */
          field: string;
          type: 'copy';
      };
/**
 * The order in which a choice's options fill its columns.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "GridDirection".
 */
export type GridDirection = 'row' | 'column';
/**
 * Where an icon sits beside its label.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "IconPosition".
 */
export type IconPosition = 'before' | 'after';
/**
 * The size of an `IconColumn`'s icons.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "IconSize".
 */
export type IconSize = 'xs' | 'sm' | 'md' | 'lg' | 'xl' | '2xl';
/**
 * A text input's `inputMode`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "InputMode".
 */
export type InputMode = 'decimal' | 'numeric' | 'tel' | 'url';
/**
 * The span of time that each value of a chart over time counts, from the start of the bucket that
 * its label names.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Interval".
 */
export type Interval = 'minute' | 'hour' | 'day' | 'week' | 'month' | 'year';
/**
 * A language that a code editor highlights and checks.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Language".
 */
export type Language = 'json';
/**
 * A button of a Markdown editor's toolbar, named as Filament's.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "MarkdownEditorTool".
 */
export type MarkdownEditorTool =
    | 'bold'
    | 'italic'
    | 'strike'
    | 'link'
    | 'heading'
    | 'blockquote'
    | 'codeBlock'
    | 'bulletList'
    | 'orderedList'
    | 'table'
    | 'attachFiles'
    | 'undo'
    | 'redo';
/**
 * The mask that a text input shows its value through. The value that the form holds and sends is
 * the unmasked one, which the server validates.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Mask".
 */
export type Mask =
    | {
          pattern: string;
      }
    | {
          money: {
              /**
               * The character before the decimals, such as `.`.
               */
              decimal: string;
              /**
               * How many digits may follow the decimal character. A whole sum has none.
               */
              precision: number;
              /**
               * The character between groups of three digits, such as `,`.
               */
              thousands: string;
          };
      };
/**
 * How long a toast shows: a number of milliseconds, or `"persistent"` until the user dismisses it.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "NotificationDuration".
 */
export type NotificationDuration = number | 'persistent';
/**
 * What an `Expr` compares a field's value with: a value, `{ "value": 3 }`, or the value of another
 * field, `{ "field": "capacity" }`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Operand".
 */
export type Operand =
    | {
          value: unknown;
      }
    | {
          field: string;
      };
/**
 * The page a form is shown on, for props such as `hiddenOn`. The View page shows it read-only.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Operation".
 */
export type Operation = 'create' | 'edit' | 'view';
/**
 * What a relationship field has chosen: a record's label, or as options, a `belongs_to_many`
 * field's records, or the records that a select in a list's items chose across the items, those of a
 * polymorphic relation with their type as `parent`. An icon picker's is its icon's drawing.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "OptionLabel".
 */
export type OptionLabel = string | SelectOption[] | IconNodes;
/**
 * The fields whose values the options of a choice field depend on: one field, sent to the
 * field-options endpoint as `?parent=3`, or several, sent as `?parent[]=3&parent[]=en` in their
 * order.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "OptionsFrom".
 */
export type OptionsFrom = string | string[];
/**
 * A page of the panel that every renderer provides, which serializes as its Inertia component's
 * name, such as `Halogen/Resources/Index`, and has its props type, such as `ResourcesIndexProps`.
 * A host's custom page keeps the name it registers, which is none of these.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "PageComponent".
 */
export type PageComponent =
    | 'Halogen/Auth/Login'
    | 'Halogen/Auth/RequestPasswordReset'
    | 'Halogen/Auth/ResetPassword'
    | 'Halogen/Auth/Register'
    | 'Halogen/Auth/EmailVerificationPrompt'
    | 'Halogen/Auth/MultiFactorChallenge'
    | 'Halogen/Auth/SetUpRequiredMultiFactorAuthentication'
    | 'Halogen/Auth/ConfirmPassword'
    | 'Halogen/Dashboard'
    | 'Halogen/Error'
    | 'Halogen/Pages/Show'
    | 'Halogen/Resources/Index'
    | 'Halogen/Resources/Create'
    | 'Halogen/Resources/Edit'
    | 'Halogen/Resources/View'
    | 'Halogen/Resources/Related'
    | 'Halogen/Activity/Index'
    | 'Halogen/OAuth/Authorize'
    | 'Halogen/Screens/Index'
    | 'Halogen/Screens/Show';
/**
 * How a file upload lays out its files.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "PanelLayout".
 */
export type PanelLayout = 'list' | 'grid';
/**
 * How a phone number is written. The value itself stays in E.164, as in `+842438260199`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "PhoneFormat".
 */
export type PhoneFormat = 'international' | 'national';
/**
 * What kind of value a query builder's constraint compares.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "QueryConstraintKind".
 */
export type QueryConstraintKind = 'text' | 'number' | 'date' | 'boolean' | 'select' | 'relationship';
/**
 * An operator of a query builder's constraint. Each has its inverse too, `{operator}.inverse`,
 * which keeps the records that the operator doesn't. A record without a value is one of them for the
 * inverse of `contains`, `starts_with`, `ends_with`, `equals` and `is`, and not for the others'.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "QueryOperator".
 */
export type QueryOperator =
    | 'contains'
    | 'starts_with'
    | 'ends_with'
    | 'equals'
    | 'is_min'
    | 'is_max'
    | 'is_after'
    | 'is_before'
    | 'is_date'
    | 'is_month'
    | 'is_year'
    | 'is_range'
    | 'is_true'
    | 'is'
    | 'is_filled';
/**
 * Where a table's row actions show. They stay in view as the other columns scroll sideways.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "RecordActionsPosition".
 */
export type RecordActionsPosition = 'afterColumns' | 'beforeColumns' | 'beforeCells';
/**
 * What a click on a table's row does. A table whose rows do nothing is `without_record_url`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "RecordClick".
 */
export type RecordClick = 'page' | 'select' | 'expand' | 'preview';
/**
 * A button of a rich editor's toolbar, named as Filament's.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "RichEditorTool".
 */
export type RichEditorTool =
    | 'bold'
    | 'italic'
    | 'underline'
    | 'strike'
    | 'subscript'
    | 'superscript'
    | 'code'
    | 'link'
    | 'highlight'
    | 'textColor'
    | 'small'
    | 'paragraph'
    | 'lead'
    | 'h1'
    | 'h2'
    | 'h3'
    | 'h4'
    | 'h5'
    | 'h6'
    | 'alignStart'
    | 'alignCenter'
    | 'alignEnd'
    | 'alignJustify'
    | 'blockquote'
    | 'codeBlock'
    | 'bulletList'
    | 'orderedList'
    | 'horizontalRule'
    | 'details'
    | 'table'
    | 'tableAddColumnBefore'
    | 'tableAddColumnAfter'
    | 'tableDeleteColumn'
    | 'tableAddRowBefore'
    | 'tableAddRowAfter'
    | 'tableDeleteRow'
    | 'tableMergeCells'
    | 'tableSplitCell'
    | 'tableToggleHeaderRow'
    | 'tableToggleHeaderCell'
    | 'tableDelete'
    | 'grid'
    | 'gridAddColumnBefore'
    | 'gridAddColumnAfter'
    | 'gridDeleteColumn'
    | 'gridDelete'
    | 'attachFiles'
    | 'customBlocks'
    | 'mergeTags'
    | 'clearFormatting'
    | 'undo'
    | 'redo';
/**
 * A button of the toolbar, or a dropdown of buttons.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "RichEditorToolbarItem".
 */
export type RichEditorToolbarItem = RichEditorTool | ToolbarButtonGroup;
/**
 * A button that saves a form with some of its fields set, such as Publish. The renderer sends the
 * form's own save with `_button={name}` in the query, and the server puts `values` over what the
 * form submits, under the fields' own rules. Its conditions read the form as it stands. None of its
 * fields may be hidden or disabled once `values` are in place: the renderer leaves such a button
 * out, and the server refuses it with a `403`, as one whose conditions hide it. The renderer also
 * leaves out a button whose values the form holds already.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "SaveButton".
 */
export type SaveButton = Visibility & {
    /**
     * What the button says.
     */
    label: string;
    /**
     * What the save's query calls the button.
     */
    name: string;
    /**
     * What the button sets, by field, as the fields submit it.
     */
    values: {
        [k: string]: unknown;
    };
};
/**
 * A built-in action in a form section's footer.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "SectionAction".
 */
export type SectionAction = 'saveSection';
/**
 * An action in a form section's footer: the built-in that saves the section alone, written as its
 * name, or a form action.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "SectionFooterAction".
 */
export type SectionFooterAction = SectionAction | FormAction;
/**
 * An action in a section's header: a form action in a form, or in an infolist, a record action
 * with its state on the record that the View page shows.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "SectionHeaderAction".
 */
export type SectionHeaderAction = FormAction | EntryAction;
/**
 * The side that the list of a `Select` opens on.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "SelectPosition".
 */
export type SelectPosition = 'top' | 'bottom';
/**
 * A key that adds the tag typed so far, written as the `KeyboardEvent.key` it matches.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "SplitKey".
 */
export type SplitKey = 'Tab' | ' ' | ',' | ';';
/**
 * A range that a stat covers, up to the current moment: `{n}d` for the last `n` times 24 hours, as
 * `30d`, `mtd` for the month so far, `qtd` for the quarter so far and `ytd` for the year so far. The
 * last three start at midnight in the time zone that the page shows its dates in.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "StatRange".
 */
export type StatRange = string;
/**
 * How a `Notification` is shown: its color and icon.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Status".
 */
export type Status = 'success' | 'warning' | 'danger' | 'info';
/**
 * What a `Summarizer` computes over the values of its column.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "SummaryKind".
 */
export type SummaryKind = 'sum' | 'average' | 'count' | 'range' | 'custom';
/**
 * A text input's `type`, when it isn't `text`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "TextInputType".
 */
export type TextInputType = 'email' | 'number' | 'password';
/**
 * The size of a `TextColumn`'s text.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "TextSize".
 */
export type TextSize = 'xs' | 'sm' | 'md' | 'lg';
/**
 * How the renderer writes a value that a number or a timestamp gives, in the reader's locale and a
 * moment in their time zone, so that no server words it.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ValueFormat".
 */
export type ValueFormat =
    | {
          /**
           * How the moment shows.
           */
          format: DateFormat;
          type: 'moment';
      }
    | {
          type: 'bytes';
      }
    | {
          type: 'duration';
      };
/**
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Version".
 */
export type Version = 1;
/**
 * Where a cell's content sits within the height of its row.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "VerticalAlignment".
 */
export type VerticalAlignment = 'start' | 'center' | 'end';
/**
 * How wide something is at most, a modal or a page's content, by Tailwind's names for the sizes, as
 * Filament's `Width` names them.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Width".
 */
export type Width = 'sm' | 'md' | 'lg' | 'xl' | '2xl' | '3xl' | '4xl' | '5xl' | '6xl' | '7xl' | 'full';

/**
 * The schema that a page carries: forms, infolists, tables, columns, filters, actions, widgets and the resource, the component union with its built-ins and its open branch, and the expressions that the browser and the server both evaluate.
 */
export interface HalogenContractV1Schema {
    [k: string]: unknown;
}
/**
 * An action a user can run, on a record, on the selected records or on a page. `name` is its wire
 * ID, which the server derives from the action's type, such as `publish-selected` for
 * `PublishSelected`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Action".
 */
export interface Action {
    /**
     * The badge on the trigger's corner, such as a count.
     */
    badge?: NavigationBadge;
    /**
     * Whether a notification's action closes the toast once the user picks it.
     */
    close?: boolean;
    /**
     * The trigger's color.
     */
    color?: Color;
    /**
     * Whether the trigger shows a badge that the server reads for each user, which the page's
     * `actionBadges` holds.
     */
    countBadge?: boolean;
    /**
     * Whether a bulk action clears the selection once it has run.
     */
    deselectRecordsAfterCompletion?: boolean;
    /**
     * The actions beside the modal's submit button, each of which opens its own modal over this one,
     * starting from this modal's validated input, and runs instead of it.
     */
    extraFooterActions?: Action[];
    /**
     * The trigger's icon.
     */
    icon?: Icon;
    /**
     * Where the trigger's icon sits beside its label, which defaults to before it.
     */
    iconPosition?: IconPosition;
    /**
     * Whether the action shows its page, such as the record's View page, in a modal over the current
     * page instead of going to it.
     */
    inModal?: boolean;
    /**
     * The keyboard shortcuts that run the action, in one string, each apart by a space, as UI SDK
     * takes them: `mod+s`, or `p mod+shift+p`.
     */
    keyBindings?: string;
    /**
     * The trigger's text, and the modal's heading unless `modalHeading` sets another. The default
     * of a built-in action, such as `Delete`, or `New post` for a create, shows in the panel's own words.
     */
    label: string;
    /**
     * The size of its container from which the trigger shows its label: below it, it is an icon
     * button.
     */
    labeledFrom?: ContainerSize;
    /**
     * Whether a notification's action marks the notification as read before it opens its URL.
     */
    markAsRead?: boolean;
    /**
     * Whether a notification's action marks the notification as unread.
     */
    markAsUnread?: boolean;
    /**
     * The entries that the modal shows of the record, above its fields, with their states in the
     * record's `ActionModal`.
     */
    modalContent?: Infolist;
    /**
     * The text under the heading, which has none unless set.
     */
    modalDescription?: string;
    /**
     * The modal's heading, which defaults to the action's label, followed by the record's title for a
     * record action, as `Publish “Hello”`.
     */
    modalHeading?: string;
    /**
     * The icon beside the heading. A danger action's defaults to a warning sign, and any other has
     * none unless set.
     */
    modalIcon?: Icon;
    /**
     * The color of the icon beside the heading, which defaults to the action's own.
     */
    modalIconColor?: Color;
    /**
     * The label of the button that runs the action, which defaults to the action's label.
     */
    modalSubmitActionLabel?: string;
    /**
     * How wide the modal is at most, set on every action that opens one: unless the action sets
     * another, `md` for a confirmation or a slide-over and `2xl` for a modal with fields, content or
     * footer actions.
     */
    modalWidth?: Width;
    /**
     * The action's wire ID.
     */
    name: string;
    /**
     * Whether the action's URL opens in a new tab.
     */
    openUrlInNewTab?: boolean;
    /**
     * The values that each row the action runs on shows at once, by column name, until the server
     * answers: what the action writes, the same on every record, for a bulk action's selected rows
     * and a record action's row alike. A record action whose state has its own `optimistic` shows
     * that instead. A refused run puts the rows back.
     */
    optimistic?: {
        [k: string]: unknown;
    };
    /**
     * The labels of the choices that the modal's selects start with by their defaults, which a field of
     * the modal's `fill` has no use for.
     */
    optionLabels?: OptionLabels;
    /**
     * Whether a button shows its color as an outline on the card, rather than filled.
     */
    outlined?: boolean;
    /**
     * Whether the action runs on the queue rather than during the request: its run answers at once,
     * and the shared `queuedRuns` prop reports its progress until a notification sums it up. A queued bulk action runs on up to
     * 100,000 records, whatever the table's `maxSelectableRecords` is.
     */
    queued?: boolean;
    /**
     * Whether the modal opens with what `GET {resource}/{key}/action-modal` answers for its record: the input
     * it starts from, its heading and description, or its content's entries.
     */
    recordModal?: boolean;
    /**
     * Whether the action asks the user to confirm before it runs.
     */
    requiresConfirmation: boolean;
    /**
     * Whether a run needs the user's password, or their second factor, confirmed within the panel's
     * timeout: the renderer asks for it before it sends the run, and a run without it leads to the
     * confirm page.
     */
    requiresPasswordConfirmation?: boolean;
    /**
     * Whether a run carries the version of the record as the page or the row showed it, which the
     * server compares with the record's current one before the action runs: a record action's in
     * its state's `version`, a bulk action's per selected row in the list's `recordVersions`.
     */
    requiresVersion?: boolean;
    /**
     * Whether the action runs on no record, as a resource's list or create page runs it: at
     * `{resource}/actions/{name}` rather than at a record's or the selection's endpoint.
     */
    resourceAction?: boolean;
    /**
     * The endpoint that a notification's action posts to, which runs a record action there under its
     * authorization and rate limit, or fetches the file that a queued run made, instead of opening a
     * URL.
     */
    runUrl?: string;
    /**
     * The components of the modal that collects the action's input before it runs.
     */
    schema?: Component[];
    /**
     * The field of a record action's input that receives the route keys of the table's selected
     * records when the action runs on a row, as "Copy category to selected" reads them.
     */
    selectedRecordsField?: string;
    /**
     * The trigger's size, which defaults to `sm`.
     */
    size?: ActionSize;
    /**
     * Whether the modal slides over from the side of the page, rather than opening in its middle.
     */
    slideOver?: boolean;
    /**
     * The trigger's tooltip. An icon button shows its label there unless this sets another.
     */
    tooltip?: string;
    /**
     * The page the action opens instead of running on the server.
     */
    url?: string;
    /**
     * How the trigger shows, when not as its place shows actions: a link in a table's rows, a
     * button in a page's header, an item in a group's menu.
     */
    view?: ActionView;
    /**
     * Whether a click outside the modal leaves it open, rather than closing it.
     */
    withoutClosingByClickingAway?: boolean;
}
/**
 * A short text, such as a count, beside a navigation item's label or on the corner of an action's
 * trigger. The navigation's badges load after the page, as the optional prop `navigationBadges`,
 * keyed by the items' URLs.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "NavigationBadge".
 */
export interface NavigationBadge {
    /**
     * The badge's color, `primary` when it has none.
     */
    color?: Color;
    /**
     * The badge's text.
     */
    label: string;
    /**
     * What the badge counts, which a tooltip shows and assistive technology reads with the item.
     */
    tooltip?: string;
}
/**
 * What the View page shows of a record: entries, the layouts that hold them, and content between them.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Infolist".
 */
export interface Infolist {
    /**
     * The columns that the infolist lays its components out in, its sections and tabs without columns of
     * their own included. Unless it sets its `columnSpan`, a `TextEntry`, an `IconEntry`, a `ColorEntry`,
     * an `ImageEntry`, a `ProgressEntry` and a `SparklineEntry` span one of them, and every other component
     * all of them. So does a `TextEntry` with `html`, `list`, `bulleted` or `lineClamp`, whose text is long.
     */
    columns: ResponsiveCount;
    /**
     * The infolist's entries, layouts and content, such as a callout, in order. A condition of theirs reads the
     * record, so the backend answers it and leaves out what it hides.
     */
    components: Component[];
    /**
     * The content locales of an infolist with translatable entries, which a switcher above it offers.
     * The page's `?locale=` names the one that the entries show, or else `active`.
     */
    locales?: FormLocales;
}
/**
 * Each value applies from its container size up to the next specified size. The base value applies below the first size.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ResponsiveCount".
 */
export interface ResponsiveCount {
    /**
     * The value from `2xl` (42rem) up.
     */
    '2xl'?: number;
    /**
     * The value from `3xl` (48rem) up.
     */
    '3xl'?: number;
    /**
     * The value from `4xl` (56rem) up.
     */
    '4xl'?: number;
    /**
     * The value from `5xl` (64rem) up.
     */
    '5xl'?: number;
    /**
     * The value from `6xl` (72rem) up.
     */
    '6xl'?: number;
    /**
     * The value from `7xl` (80rem) up.
     */
    '7xl'?: number;
    /**
     * The value below the first size that sets one, and at every size when none does.
     */
    default?: number;
    /**
     * The value from `lg` (32rem) up.
     */
    lg?: number;
    /**
     * The value from `md` (28rem) up.
     */
    md?: number;
    /**
     * The value from `sm` (24rem) up.
     */
    sm?: number;
    /**
     * The value from `xl` (36rem) up.
     */
    xl?: number;
    /**
     * The value from `xs` (20rem) up.
     */
    xs?: number;
}
/**
 * The props every built-in field has.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FieldBase".
 */
export interface FieldBase {
    /**
     * What the label's row shows after the label, before the hint.
     */
    afterLabel?: FieldSlot[];
    /**
     * Whether the page focuses the field when it opens.
     */
    autofocus?: boolean;
    /**
     * What shows under the input, after the helper text.
     */
    belowContent?: FieldSlot[];
    /**
     * Where the component sits in its grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its grid's columns the component spans, which defaults to what its grid sets.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its grid that the component starts at.
     */
    columnStart?: ResponsiveCount;
    /**
     * The value the create page starts with. A field that chooses among options starts with the value of one,
     * which is text on a column of numbers too, or with a list of them. A yes or no choice starts with a boolean.
     */
    default?: unknown;
    /**
     * Whether the field keeps its value while a condition hides it: the form submits it, and the
     * server validates and writes it, as it does a shown field's.
     */
    dehydratedWhenHidden?: boolean;
    /**
     * Fills the field from another field's value as the user types it, until the user edits this one.
     */
    deriveFrom?: DeriveFrom;
    /**
     * Whether every page shows the field disabled. A disabled field submits nothing, and the server
     * neither validates nor writes it.
     */
    disabled?: boolean;
    /**
     * The pages that show the field disabled, when not all of them do.
     */
    disabledOn?: Operation[];
    /**
     * Disables the field while the condition holds. A disabled field submits nothing.
     */
    disabledWhen?: Expr;
    /**
     * Text shown under the input.
     */
    helperText?: string;
    /**
     * HTML shown under the input in place of `helperText`, which the server rendered from Markdown
     * and sanitized.
     */
    helperTextHtml?: string;
    /**
     * Whether the label is only read out to screen readers.
     */
    hiddenLabel?: boolean;
    /**
     * The pages that leave the field out.
     */
    hiddenOn?: Operation[];
    /**
     * Hides the field while the condition holds.
     */
    hiddenWhen?: Expr;
    /**
     * A short note beside the label.
     */
    hint?: string;
    /**
     * The actions beside the hint, at the end of the label's row.
     */
    hintActions?: FormAction[];
    /**
     * The color of the hint and its icon.
     */
    hintColor?: Color;
    /**
     * HTML beside the label in place of `hint`, which the server rendered from Markdown and
     * sanitized.
     */
    hintHtml?: string;
    /**
     * The icon beside the hint.
     */
    hintIcon?: Icon;
    /**
     * The tooltip of the hint's icon, which then shows as a button that the keyboard reaches.
     */
    hintIconTooltip?: string;
    /**
     * Whether the label sits beside the input rather than above it, from the `sm` container size up.
     */
    inlineLabel?: boolean;
    /**
     * The label of the input.
     */
    label: string;
    /**
     * Sends the form's state to the server when the field changes, whose `after_state_updated`
     * answers with what it changed in the form.
     */
    live?: LiveField;
    /**
     * Whether the server validates the field once the user leaves it after changing it, through a
     * Precognition request that names it alone, so its error shows before the form is submitted.
     */
    liveValidation?: boolean;
    /**
     * The column the field writes, which is also the input's key.
     */
    name: string;
    /**
     * Text shown in the empty input.
     */
    placeholder?: string;
    /**
     * The actions before the input, inside its box.
     */
    prefixActions?: FormAction[];
    /**
     * Whether the field shows its value without letting the user change it. Like a disabled field,
     * it submits nothing.
     */
    readOnly?: boolean;
    /**
     * Whether both the create and the edit page require a value.
     */
    required: boolean;
    /**
     * The content locales that a translatable field requires a value in, by default the form's first.
     */
    requiredLocales?: string[];
    /**
     * The one page that requires a value, when only one does, such as a password required on create.
     */
    requiredOn?: Operation[];
    /**
     * Requires a value while the condition holds, on top of `required` and `requiredOn`.
     */
    requiredWhen?: Expr;
    /**
     * The actions after the input, inside its box.
     */
    suffixActions?: FormAction[];
    /**
     * Whether the field's value is a map of the form's content locales to a value each, such as
     * `{"en": "Hello", "vi": "Xin chào"}`. The form shows the active locale's, keeps every locale's
     * unsaved input as the user switches, and submits the whole map. Its errors name the locale, as
     * `title.vi`.
     */
    translatable?: boolean;
    /**
     * Whether a policy decides who sees the field (`visible_for`): the page then tells no other user
     * about it, such as by the focus that a user shows on it.
     */
    visibleTo?: boolean;
    /**
     * Shows the field only while the condition holds.
     */
    visibleWhen?: Expr;
    /**
     * Whether the label leaves out the mark that a required field shows.
     */
    withoutRequiredMark?: boolean;
}
/**
 * Each value applies from its container size up to the next specified size. The base value applies below the first size.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ResponsiveOrder".
 */
export interface ResponsiveOrder {
    /**
     * The value from `2xl` (42rem) up.
     */
    '2xl'?: number;
    /**
     * The value from `3xl` (48rem) up.
     */
    '3xl'?: number;
    /**
     * The value from `4xl` (56rem) up.
     */
    '4xl'?: number;
    /**
     * The value from `5xl` (64rem) up.
     */
    '5xl'?: number;
    /**
     * The value from `6xl` (72rem) up.
     */
    '6xl'?: number;
    /**
     * The value from `7xl` (80rem) up.
     */
    '7xl'?: number;
    /**
     * The value below the first size that sets one, and at every size when none does.
     */
    default?: number;
    /**
     * The value from `lg` (32rem) up.
     */
    lg?: number;
    /**
     * The value from `md` (28rem) up.
     */
    md?: number;
    /**
     * The value from `sm` (24rem) up.
     */
    sm?: number;
    /**
     * The value from `xl` (36rem) up.
     */
    xl?: number;
    /**
     * The value from `xs` (20rem) up.
     */
    xs?: number;
}
/**
 * Each value applies from its container size up to the next specified size. The base value applies below the first size.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ResponsiveColumnSpan".
 */
export interface ResponsiveColumnSpan {
    /**
     * The value from `2xl` (42rem) up.
     */
    '2xl'?: ColumnSpan;
    /**
     * The value from `3xl` (48rem) up.
     */
    '3xl'?: ColumnSpan;
    /**
     * The value from `4xl` (56rem) up.
     */
    '4xl'?: ColumnSpan;
    /**
     * The value from `5xl` (64rem) up.
     */
    '5xl'?: ColumnSpan;
    /**
     * The value from `6xl` (72rem) up.
     */
    '6xl'?: ColumnSpan;
    /**
     * The value from `7xl` (80rem) up.
     */
    '7xl'?: ColumnSpan;
    /**
     * The value below the first size that sets one, and at every size when none does.
     */
    default?: ColumnSpan;
    /**
     * The value from `lg` (32rem) up.
     */
    lg?: ColumnSpan;
    /**
     * The value from `md` (28rem) up.
     */
    md?: ColumnSpan;
    /**
     * The value from `sm` (24rem) up.
     */
    sm?: ColumnSpan;
    /**
     * The value from `xl` (36rem) up.
     */
    xl?: ColumnSpan;
    /**
     * The value from `xs` (20rem) up.
     */
    xs?: ColumnSpan;
}
/**
 * Where a field takes its value from while the user hasn't edited it: another field's value, as
 * `using` turns it into this one's.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "DeriveFrom".
 */
export interface DeriveFrom {
    /**
     * The field whose value this one follows.
     */
    field: string;
    /**
     * How the value of `field` becomes this field's.
     */
    using: Derive;
}
/**
 * When a live field sends the form's state: as its value changes, unless it waits for the user to
 * leave it or to stop typing.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "LiveField".
 */
export interface LiveField {
    /**
     * How many milliseconds it waits after the last change.
     */
    debounce?: number;
    /**
     * Whether it waits for the user to leave the field.
     */
    onBlur?: boolean;
}
/**
 * A merge tag of a rich editor or a text input, which the value holds by its name and the application replaces
 * with the tag's own value.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "MergeTag".
 */
export interface MergeTag {
    /**
     * What the menu calls it. A rich editor shows it in the content too, written `{{ label }}`.
     */
    label: string;
    /**
     * The name that the value holds.
     */
    name: string;
}
/**
 * Options of a `Select` or a `CheckboxList` shown under a heading.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "OptionGroup".
 */
export interface OptionGroup {
    /**
     * The group's heading in the list of options.
     */
    label: string;
    /**
     * The options in the group, in order.
     */
    options: SelectOption[];
}
/**
 * One option of a `Select`. The value is the text the browser sends for it.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "SelectOption".
 */
export interface SelectOption {
    /**
     * A line under the label that says more of the option.
     */
    description?: string;
    /**
     * The icon before the label.
     */
    icon?: Icon;
    /**
     * The URL of the image before the label, such as a person's avatar.
     */
    image?: string;
    /**
     * The option's text.
     */
    label: string;
    /**
     * The value of the option that this one sits under: in a tree, its parent's, or none at the tree's root,
     * and among the option labels of a list's items, the type of a polymorphic relation's record, since
     * records of two types may share a key.
     */
    parent?: string;
    /**
     * What the option carries for a component of the host's own, such as a file's dimensions. No renderer draws it.
     */
    props?: unknown;
    /**
     * The value that the field submits.
     */
    value: string;
}
/**
 * The codes of a standard that a `Select` offers. The renderer names each in the viewer's language
 * and sorts them by name.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "OptionsSource".
 */
export interface OptionsSource {
    /**
     * The codes that the select offers. The value may be another that the server takes, such as a
     * time zone's former name, which the renderer names too.
     */
    codes: string[];
    /**
     * The standard that the codes come from.
     */
    kind: CodeKind;
    /**
     * Those of `codes` that show first, in this order.
     */
    preferred?: string[];
}
/**
 * The related model that a `Select` chooses a record of.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Relationship".
 */
export interface Relationship {
    /**
     * Whether the options leave out the record being edited, whose route key the renderer sends
     * as `record`.
     */
    ignoreRecord?: boolean;
    /**
     * Whether the renderer loads the first options as the field mounts, rather than when it opens.
     */
    preload?: boolean;
    /**
     * The related model's column that labels each option.
     */
    titleAttribute: string;
}
/**
 * The modals that a select opens for one type of a polymorphic relation, as `Select`'s own
 * `createOptionForm`, `editOptionForm` and `tableSelect` do for its one related model.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "OptionModals".
 */
export interface OptionModals {
    /**
     * Whether the user may create a record of the type in a modal, through its resource's form,
     * and choose it.
     */
    createOptionForm?: boolean;
    /**
     * Whether the user may edit the chosen record of the type in a modal, through its resource's
     * form.
     */
    editOptionForm?: boolean;
    /**
     * Whether the user may choose from the type's resource's table in a modal.
     */
    tableSelect?: boolean;
}
/**
 * The props every built-in entry has. An entry shows a value of the record and writes nothing: the
 * record carries the value under its `name`, and `EntryStates` its URL.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "EntryBase".
 */
export interface EntryBase {
    /**
     * How the value aligns. It defaults to the start.
     */
    alignment?: Alignment;
    /**
     * Where the component sits in its grid's order: before the others below zero, after them above it.
     */
    columnOrder?: ResponsiveOrder;
    /**
     * How many of its grid's columns the component spans, which defaults to what its grid sets.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The column of its grid that the component starts at.
     */
    columnStart?: ResponsiveCount;
    /**
     * Text shown under the value.
     */
    helperText?: string;
    /**
     * Whether the label is only read out to screen readers.
     */
    hiddenLabel?: boolean;
    /**
     * The pages that leave the entry out.
     */
    hiddenOn?: Operation[];
    /**
     * Whether the label sits beside the value rather than above it.
     */
    inlineLabel?: boolean;
    /**
     * The label, above the value or beside it.
     */
    label: string;
    /**
     * The key of the entry's value in the record.
     */
    name: string;
    /**
     * Whether the entry's URL, when the record gives it one, opens in a new tab.
     */
    openUrlInNewTab?: boolean;
    /**
     * Text shown when the entry has no value, as on the create page.
     */
    placeholder?: string;
    /**
     * The action whose button follows the value. Absent on a record that doesn't offer it to the user.
     */
    suffixAction?: EntryAction;
    /**
     * Text shown on hover or focus of the value.
     */
    tooltip?: string;
}
/**
 * An action that an entry shows beside its value, with what it is on the record that the page shows.
 * The View page receives its state; anywhere else, it has none, and the action doesn't show.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "EntryAction".
 */
export interface EntryAction {
    /**
     * The action, as the user may see it.
     */
    action: Action;
    /**
     * What the action is on the record. None where no record is, as in the resource's schema.
     */
    state?: RecordActionState;
}
/**
 * What an action is on one record, which the page receives per record beside the schema. A record
 * that hides an action has no state for it.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "RecordActionState".
 */
export interface RecordActionState {
    /**
     * The policy's denial, which the trigger shows as a danger toast instead of running the
     * action, for an action that the user may not run on the record.
     */
    authorizationNotification?: string;
    /**
     * The badge on the trigger's corner on the record, in place of the action's.
     */
    badge?: NavigationBadge;
    /**
     * The trigger's color on the record, in place of the action's.
     */
    color?: Color;
    /**
     * Whether the record shows the action disabled.
     */
    disabled?: boolean;
    /**
     * The trigger's icon on the record, in place of the action's.
     */
    icon?: Icon;
    /**
     * The trigger's label on the record, in place of the action's.
     */
    label?: string;
    /**
     * The values that the record's row shows at once, by column name, as the action runs, until the
     * server answers: what the action writes, for an optimistic action. A refused run puts the row
     * back.
     */
    optimistic?: {
        [k: string]: unknown;
    };
    /**
     * The trigger's tooltip on the record, in place of the action's: why the action is disabled, such as the policy's denial, or what the record says of the action.
     */
    tooltip?: string;
    /**
     * The page that a URL action opens for the record.
     */
    url?: string;
    /**
     * The record's version as the page or the row shows it, which the action's run sends in `If-Match`: for an action that requires one, and for the Delete of an Edit page.
     */
    version?: RecordVersion;
}
/**
 * How a text column or entry formats its value.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "TextFormat".
 */
export interface TextFormat {
    /**
     * Whether the initials of the person that the value names show before it, in a tone that the name picks.
     */
    avatar?: boolean;
    /**
     * Whether the value shows as a badge.
     */
    badge?: boolean;
    /**
     * Whether a list shows one item per line, each after a bullet.
     */
    bulleted?: boolean;
    /**
     * The color of the values that `colors` doesn't name. A badge without one is gray.
     */
    color?: Color;
    /**
     * Colors by value. A match takes precedence over `color`.
     */
    colors?: ValueColor[];
    /**
     * Whether a button copies the value to the clipboard.
     */
    copyable?: boolean;
    /**
     * How long the date of a `format` is written, medium without one, as in "Mar 4, 2026".
     */
    dateStyle?: DateStyle;
    /**
     * The moment shown on hover or focus of a timestamp, in this format.
     */
    dateTooltip?: DateFormat;
    /**
     * Whether a list that `limitList` cuts offers to show its other items, and to hide them again.
     */
    expandableLimitedList?: boolean;
    /**
     * The font of the text. It defaults to the panel's sans-serif.
     */
    fontFamily?: FontFamily;
    /**
     * Shows a timestamp, a date or a time of day in the viewer's locale, and a timestamp in their time zone.
     */
    format?: DateFormat;
    /**
     * Whether to show the value as rich content. The server sanitizes the HTML or renders it from Markdown.
     */
    html?: boolean;
    /**
     * An icon before the value.
     */
    icon?: Icon;
    /**
     * The text shown for each value, in place of the value.
     */
    labels?: ValueLabel[];
    /**
     * How many characters show before the text is cut, with the whole text on hover.
     */
    limit?: number;
    /**
     * How many items of a list show, followed by how many more there are.
     */
    limitList?: number;
    /**
     * How many lines wrapped text shows before it is cut.
     */
    lineClamp?: number;
    /**
     * Whether a list shows one item per line, rather than separated by commas.
     */
    list?: boolean;
    /**
     * Shows the name of the code that the value holds, such as "Vietnam" for `VN`.
     */
    nameOf?: CodeKind;
    /**
     * Shows a number in the viewer's locale, or an amount of money in a currency.
     */
    numeric?: NumberFormat;
    /**
     * Shows a phone number that the value holds in E.164 in this format, with a link that calls it.
     */
    phone?: PhoneFormat;
    /**
     * Text before the value, such as a currency sign.
     */
    prefix?: string;
    /**
     * The text that splits a text value into the items of a list, as in `","`.
     */
    separator?: string;
    /**
     * The size of the text. It defaults to small, the table's own.
     */
    size?: TextSize;
    /**
     * Text after the value, such as a unit.
     */
    suffix?: string;
    /**
     * How long the time of a `format` is written, short without one, as in "2:30 PM".
     */
    timeStyle?: DateStyle;
    /**
     * The IANA time zone that a timestamp shows in, rather than the panel's.
     */
    timezone?: string;
    /**
     * The weight of the text. It defaults to normal.
     */
    weight?: FontWeight;
    /**
     * How many words show before the text is cut, with the whole text on hover.
     */
    words?: number;
    /**
     * Whether long text wraps onto more lines.
     */
    wrap?: boolean;
}
/**
 * The color of the cells whose value is `value`, the column's value as the record carries it.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ValueColor".
 */
export interface ValueColor {
    /**
     * The color of the cells with the value.
     */
    color: Color;
    /**
     * The value, as the record carries it.
     */
    value: unknown;
}
/**
 * The text shown for the cells whose value is `value`, the column's value as the record carries it.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ValueLabel".
 */
export interface ValueLabel {
    /**
     * The text shown for the value.
     */
    label: string;
    /**
     * The value, as the record carries it.
     */
    value: unknown;
}
/**
 * How a `TextColumn` shows a number, with the browser's `Intl.NumberFormat`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "NumberFormat".
 */
export interface NumberFormat {
    /**
     * Whether the number shows in its short form, as in "1.2K" or "₫12M".
     */
    compact?: boolean;
    /**
     * The ISO 4217 code of the currency of an amount of money, as in `"EUR"`. A currency of the record's
     * own arrives in its cell's state, or for an entry in the record's `$currencies`, and wins.
     */
    currency?: string;
    /**
     * How many digits follow the decimal separator. It defaults to the locale's, or to the
     * currency's for money.
     */
    decimalPlaces?: number;
    /**
     * What the value is divided by before it shows, as `100` for an amount stored in cents.
     */
    divideBy?: number;
    /**
     * The BCP 47 locale that writes the number, as in `"vi-VN"`, rather than the panel's.
     */
    locale?: string;
    /**
     * Whether the value counts the minor unit of its currency, as an amount stored in cents: it is divided by what ISO 4217 gives that currency, 100 for `USD`, 1 for `JPY` and 1000 for `KWD`, and shows with as many digits unless `decimalPlaces` says otherwise. A value without a currency shows as it is. It takes no `divideBy`.
     */
    minorUnits?: boolean;
}
/**
 * The icon of the cells whose value is `value`, the column's value as the record carries it.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ValueIcon".
 */
export interface ValueIcon {
    /**
     * The icon shown for the value.
     */
    icon: Icon;
    /**
     * The value, as the record carries it.
     */
    value: unknown;
}
/**
 * Where a component that writes nothing itself, such as a layout, is shown: the pages that hide
 * it, and the conditions over the form's values that show or hide it. Its fields carry them too, so
 * that a field it hides submits nothing. A layout whose every component hides hides too.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Visibility".
 */
export interface Visibility {
    /**
     * The pages that leave the layout out.
     */
    hiddenOn?: Operation[];
    /**
     * Hides the component while the condition holds.
     */
    hiddenWhen?: Expr;
    /**
     * Shows the component only while the condition holds.
     */
    visibleWhen?: Expr;
}
/**
 * The one related record that a layout of a form edits, of a has-one or a belongs-to relationship.
 * The form takes the layout as one field, named for the relationship, which the layout's conditions
 * hide, show or disable whole. Its children are named within it, so an error of one is at `customer.email`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "LayoutRelationship".
 */
export interface LayoutRelationship {
    /**
     * Disables the record's fields while the condition holds over the values of the form around it. The record
     * then submits nothing.
     */
    disabledWhen?: Expr;
    /**
     * The name of the related record's key, such as `id`, under which the values of a record that exists hold it.
     * A save writes no other record than the one that the values name. Empty for a relation manager's join row,
     * which the owner record and the related record name.
     */
    key: string;
    /**
     * What the panel calls the record where it names the form's fields, as in a conflict of two saves.
     */
    label: string;
    /**
     * The relationship's name, such as `customer`.
     */
    name: string;
}
/**
 * A shape, as its width over its height, such as 16:9.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "AspectRatio".
 */
export interface AspectRatio {
    /**
     * The height's share.
     */
    height: number;
    /**
     * The width's share.
     */
    width: number;
}
/**
 * The bounds of an image's width and height, in pixels, each optional.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ImageDimensions".
 */
export interface ImageDimensions {
    /**
     * How tall the image is at most.
     */
    maxHeight?: number;
    /**
     * How wide the image is at most.
     */
    maxWidth?: number;
    /**
     * How tall the image is at least.
     */
    minHeight?: number;
    /**
     * How wide the image is at least.
     */
    minWidth?: number;
}
/**
 * A column of a `RepeatableEntry`'s table, which heads the cells of one of its children.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "RepeatableEntryColumn".
 */
export interface RepeatableEntryColumn {
    /**
     * How the header and its cells align. It defaults to the start.
     */
    alignment?: Alignment;
    /**
     * Whether the header is only read out to screen readers.
     */
    hiddenHeaderLabel?: boolean;
    /**
     * The column's header.
     */
    label: string;
    /**
     * The column's width, as a CSS length such as `12rem`.
     */
    width?: string;
    /**
     * Whether a long header wraps onto more lines.
     */
    wrapHeader?: boolean;
}
/**
 * A custom block that an editor declares. Its form, which the user fills as they insert or edit
 * the block, is at `{resource}/fields/{field}/blocks/{id}`, and a `POST` there with the form's
 * values answers its config and preview (`RichEditorBlockPreview`). A `POST` to
 * `{resource}/fields/{field}/blocks/{id}/preview` with a config that the content holds answers its
 * preview without the form's rules.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "RichEditorBlock".
 */
export interface RichEditorBlock {
    /**
     * The icon beside its label in the custom blocks tool.
     */
    icon?: Icon;
    /**
     * What the content stores as the block's `data-id`.
     */
    id: string;
    /**
     * What the custom blocks tool and the block's frame call it.
     */
    label: string;
}
/**
 * A color of the text color tool, stored as the text's `data-color`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "TextColor".
 */
export interface TextColor {
    /**
     * The CSS color in light mode.
     */
    color: string;
    /**
     * The CSS color in dark mode.
     */
    darkColor: string;
    /**
     * What the tool names the color, or for one of the default colors, which the panel names in
     * its own words, nothing.
     */
    label?: string;
    /**
     * The key that the content stores.
     */
    name: string;
}
/**
 * A dropdown of the toolbar, as Filament's `ToolbarButtonGroup`: a trigger that shows the icon of
 * its active tool, or `icon`, and opens its tools.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ToolbarButtonGroup".
 */
export interface ToolbarButtonGroup {
    /**
     * The trigger's icon, which stays as the active tool changes.
     */
    icon?: Icon;
    /**
     * What the trigger is named.
     */
    label: string;
    /**
     * Whether the dropdown lists its tools by their labels beside their icons.
     */
    textualButtons?: boolean;
    /**
     * The tools that the dropdown holds.
     */
    tools: RichEditorTool[];
}
/**
 * A column of a `Repeater`'s `table`, which heads the cells of one of its components.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "RepeaterColumn".
 */
export interface RepeaterColumn {
    /**
     * How the header and its cells align.
     */
    alignment?: Alignment;
    /**
     * Whether the header is hidden from sight.
     */
    hiddenHeaderLabel?: boolean;
    /**
     * The header, which screen readers read out even when it is hidden.
     */
    label: string;
    /**
     * Whether the header carries the required mark.
     */
    required?: boolean;
    /**
     * The column's width, as a CSS length.
     */
    width?: string;
    /**
     * Whether a long header wraps onto more lines.
     */
    wrapHeader?: boolean;
}
/**
 * A type of block of a `Builder`: the `type` its blocks carry, and the form of its `children`
 * that their `data` fills, laid out in its `columns`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "BuilderBlock".
 */
export interface BuilderBlock {
    /**
     * The fields and layouts of each block of this type.
     */
    children: Component[];
    /**
     * The columns that each block lays its children out in.
     */
    columns: ResponsiveCount;
    /**
     * The heading of the picker's group that offers the block, none for the blocks that the picker
     * offers first, under no heading.
     */
    group?: string;
    /**
     * The icon beside the block's name in the picker, and with `blockIcons`, on its items.
     */
    icon?: Icon;
    /**
     * The block's name in the menu that adds one, and on its items.
     */
    label: string;
    /**
     * The most blocks of this type the list takes, past which the picker no longer offers it.
     */
    maxItems?: number;
    /**
     * The block's type, which each item stores beside its data.
     */
    name: string;
}
/**
 * The color of a progress bar from a share of its maximum up.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ProgressThreshold".
 */
export interface ProgressThreshold {
    /**
     * The color of the bar.
     */
    color: Color;
    /**
     * The share of the maximum, in percent, from which the bar takes the color.
     */
    from: number;
}
/**
 * What a host's field takes of each file that it uploads. The value names an upload by the token that
 * the route answers, and the field's own code takes the file as the record saves.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "CustomFieldUpload".
 */
export interface CustomFieldUpload {
    /**
     * The MIME types, such as `application/pdf` or `image/*`, or the extensions, such as `pdf`, that
     * the file picker offers. The server checks each upload's content against them.
     */
    acceptedFileTypes?: string[];
    /**
     * Whether the files are images.
     */
    image?: boolean;
    /**
     * The largest file the field takes, in kilobytes of 1,024 bytes.
     */
    maxSize?: number;
    /**
     * The smallest file the field takes, in kilobytes of 1,024 bytes.
     */
    minSize?: number;
}
/**
 * A component that a plugin's renderer package registers under its `component`, with its own props: the extension point of the component union. Its name is none of the built-ins', and it has no `custom` key, which a host's field, entry or layout has.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "OpenComponent".
 */
export interface OpenComponent {
    /**
     * The name that the plugin registers the component under.
     */
    component: string;
    custom?: never;
    [k: string]: unknown;
}
/**
 * The content locales of a form with translatable fields: each that the switcher offers, in the
 * panel's order, and the one that the form shows first. The content locale is apart from the
 * interface's language: an editor may write Vietnamese in an English panel.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FormLocales".
 */
export interface FormLocales {
    /**
     * The locales that the switcher offers, in the panel's order. The first is the one whose value an
     * expression over a translatable field reads, in the browser and on the server alike.
     *
     * @minItems 1
     */
    available: [ContentLocale, ...ContentLocale[]];
    /**
     * The locale that the form shows first, one of `available`.
     */
    active: string;
}
/**
 * A content locale that a form's switcher offers.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ContentLocale".
 */
export interface ContentLocale {
    /**
     * Its BCP 47 tag, such as `vi`, under which a translatable field's value holds it.
     */
    code: string;
    /**
     * Its name in the interface's language, such as "Vietnamese".
     */
    label: string;
}
/**
 * The labels of the records that a record's relationship fields have chosen, by field, or for a
 * select in a list's items, by its path, as `sections.story.post_id`, which the edit and View pages
 * preload. Those at such a path also name what an item that the user adds to the list starts with.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "OptionLabels".
 */
export interface OptionLabels {
    [k: string]: OptionLabel;
}
/**
 * Actions shown together in one dropdown menu, whose trigger is an icon button, or for bulk
 * actions a button, unless `view` sets another. A group in the group is a section of the menu, set
 * apart from the others by a divider. With `buttonGroup`, the actions show as one row of joined
 * buttons instead of a menu.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ActionGroup".
 */
export interface ActionGroup {
    /**
     * The badge on the trigger's corner, such as a count.
     */
    badge?: NavigationBadge;
    /**
     * Whether the actions show as one row of joined buttons, rather than in a menu.
     */
    buttonGroup?: boolean;
    /**
     * The trigger's color.
     */
    color?: Color;
    /**
     * Where the menu opens beside its trigger, which defaults to below it, up to its end.
     */
    dropdownPlacement?: DropdownPlacement;
    /**
     * The actions in the menu, and its sections, in order.
     */
    group: ActionItem[];
    /**
     * The trigger's icon, which defaults to an ellipsis on an icon button.
     */
    icon?: Icon;
    /**
     * Where the trigger's icon sits beside its label, which defaults to before it.
     */
    iconPosition?: IconPosition;
    /**
     * The trigger's label, which defaults to "Open actions", or for bulk actions "Bulk actions".
     */
    label?: string;
    /**
     * The size of its container from which the trigger shows its label: below it, it is an icon
     * button.
     */
    labeledFrom?: ContainerSize;
    /**
     * How tall the menu grows, in pixels, before it scrolls, which defaults to the room that the
     * page leaves it.
     */
    maxHeight?: number;
    /**
     * Whether a button trigger shows its color as an outline on the card, rather than filled.
     */
    outlined?: boolean;
    /**
     * The trigger's size, which defaults to `sm`.
     */
    size?: ActionSize;
    /**
     * The trigger's tooltip.
     */
    tooltip?: string;
    /**
     * How the trigger shows, when not as an icon button, or for bulk actions a button.
     */
    view?: ActionView;
}
/**
 * What an action's modal shows of one record, which the modal reads as it opens, under the run's
 * authorization: `GET {resource}/{key}/action-modal?action={name}`, or a relation manager's `GET
 * {resource}/{key}/relations/{relation}/{related}/action-modal`, with a footer action's parent input as
 * JSON in `input`. A refusal is a `403` with an `ErrorResponse`, a footer action's invalid parent
 * input a `422` with a `ValidationErrorResponse`, and an unknown action or record a `404`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ActionModal".
 */
export interface ActionModal {
    /**
     * The states of the entries of the action's `modalContent`.
     */
    content?: EntryStates;
    /**
     * The description, in place of the action's `modalDescription`.
     */
    description?: string;
    /**
     * The input that the modal's fields start from, by field, in place of their defaults.
     */
    fill?: {
        [k: string]: unknown;
    };
    /**
     * What each of the action's `extraFooterActions` is on the record for the user, by name: the
     * modal hides a footer action without a state, shows a disabled one with its tooltip, and toasts a
     * denied one's `authorizationNotification` when it is chosen.
     */
    footerActions?: {
        [k: string]: RecordActionState;
    };
    /**
     * The heading, in place of the action's `modalHeading`.
     */
    heading?: string;
    /**
     * The drawings of the icons that `footerActions` names.
     */
    iconNodes?: IconNodes;
    /**
     * The labels of the choices that the modal's selects start with.
     */
    optionLabels?: OptionLabels;
}
/**
 * What a record's entries show: their values, and the URLs that those with one link to, by entry
 * name. A lazy section of an infolist loads its entries' states as one prop.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "EntryStates".
 */
export interface EntryStates {
    /**
     * The drawings of the icons that the values of the icon entries name, and of those that the entries have on the record. Absent without one, and in the items of a repeated entry.
     */
    iconNodes?: IconNodes;
    /**
     * The URLs that the entries link to, by entry name.
     */
    urls: {
        [k: string]: string;
    };
    /**
     * The entries' values, by entry name, under `$locales` the content locale that gave each translatable
     * entry's value where the shown locale had none, under `$maxValues` the maximum of each progress
     * entry that has the record's own, under `$currencies` the currency of each amount that has the record's own,
     * under `$peeks` the peek of each entry that has one, and under `$entries` what the closures of each entry give
     * the record, as a record's `$locales`, `$maxValues`, `$currencies`, `$peeks` and `$entries`.
     */
    values: {
        [k: string]: unknown;
    };
}
/**
 * A layout that groups a table's records into the columns of a board, by the value of a column. A move of a card writes the column through `PATCH {panel}/{resource}/{key}/columns/{column}`, as a select column's cell does, and the page's `boardColumns` counts the records of each column.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Board".
 */
export interface Board {
    /**
     * The model's column that a move writes, whose value each record carries.
     */
    column: string;
    /**
     * The columns of a board by an enum, in order. A board by a relation has none: its columns are related records, which the page's `boardColumns` labels.
     */
    columns?: BoardColumn[];
}
/**
 * A column of a board: a value of the board's column.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "BoardColumn".
 */
export interface BoardColumn {
    /**
     * The value's color.
     */
    color?: Color;
    /**
     * The value's icon.
     */
    icon?: Icon;
    /**
     * The value's label.
     */
    label: string;
    /**
     * The value, as text.
     */
    value: string;
}
/**
 * A link of a page's breadcrumbs: the page above it that it names, such as a record's list.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Breadcrumb".
 */
export interface Breadcrumb {
    /**
     * The page's name.
     */
    title: string;
    /**
     * The page's URL, or none for a page that the user may not open.
     */
    url?: string;
}
/**
 * The props every built-in column has.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ColumnBase".
 */
export interface ColumnBase {
    /**
     * How the header and the cells align their content. It defaults to the start.
     */
    alignment?: Alignment;
    /**
     * The place the column takes on the card that shows a record where the table's container is
     * too narrow for its rows. Without one, the card leaves the column out, and the record's page
     * shows it.
     */
    card?: CardRole;
    /**
     * Whether the column takes the width that the others leave, in the table and in a split.
     */
    grow?: boolean;
    /**
     * Text shown on hover or focus of the header.
     */
    headerTooltip?: string;
    /**
     * The header's text.
     */
    label: string;
    /**
     * The column the cell shows, which is also the record's key.
     */
    name: string;
    /**
     * Whether the table's search looks in the column.
     */
    searchable: boolean;
    /**
     * Whether the column has a search of its own under its header, `search_columns[name]=..`.
     */
    searchableIndividually?: boolean;
    /**
     * Whether the header sorts the table by the column.
     */
    sortable: boolean;
    /**
     * Whether the user can hide and show the column.
     */
    toggleable: boolean;
    /**
     * Whether a toggleable column starts hidden, until the user shows it.
     */
    toggledHiddenByDefault?: boolean;
    /**
     * Where the cells' content sits within the height of their rows. It defaults to the middle.
     */
    verticalAlignment?: VerticalAlignment;
    /**
     * The size of the table's container from which the column shows. Below it, the column is hidden.
     */
    visibleFrom?: ContainerSize;
    /**
     * The column's CSS width, as in `"1%"` or `"12rem"`.
     */
    width?: string;
    /**
     * Whether the header wraps onto more lines rather than widen the column.
     */
    wrapHeader?: boolean;
}
/**
 * A summary of a column's values, whose value a list's summaries carry
 * under its `kind`, for the page, for all the matching records and for each group.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Summarizer".
 */
export interface Summarizer {
    /**
     * Whether a `count` of an `IconColumn` counts the records of each value that the column draws an
     * icon for, which the summary's `icons` carries.
     */
    icons?: boolean;
    /**
     * What the summary computes, which also names its value.
     */
    kind: SummaryKind;
    /**
     * What the summary's value is headed by, rather than the kind's own word. A `custom` summary
     * always has one.
     */
    label?: string;
    /**
     * The BCP 47 locale that writes the summary's value, as in `"vi-VN"`, rather than the column's
     * or the panel's.
     */
    locale?: string;
    /**
     * The name of a `custom` summary, which it always has, under which a list's summaries carry its value
     * in `custom`.
     */
    name?: string;
    /**
     * Whether a `custom` summary's value is text, which shows as it is, rather than a number or a
     * moment, which shows as the column writes its values.
     */
    plain?: boolean;
}
/**
 * The props every built-in filter has.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FilterBase".
 */
export interface FilterBase {
    /**
     * Whether the filter shows whatever the user chose, which `always_visible` sets. Once one of a
     * table's filters does, each of the others shows as the user adds it, or while it filters the list.
     */
    alwaysOn?: boolean;
    /**
     * The filter's label.
     */
    label: string;
    /**
     * The filter's key in `filter[name]`.
     */
    name: string;
    /**
     * Whether the list shows the filter as a button of its own beside its search, which applies as it changes. A table has at most three.
     */
    promoted?: boolean;
}
/**
 * The belongs-to relationship of a `SelectFilter`, whose related records it offers.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FilterRelationship".
 */
export interface FilterRelationship {
    /**
     * The relationship's name, which the options endpoint reads.
     */
    name: string;
    /**
     * The related model's column that labels each option.
     */
    titleAttribute: string;
}
/**
 * The create and edit form of a resource.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Form".
 */
export interface Form {
    /**
     * The columns that the form lays its components out in, as many of two as its container fits
     * unless it sets them. Each component spans all of them unless it sets its `columnSpan`.
     */
    columns: ResponsiveCount;
    /**
     * The form's fields, entries and layouts, in order.
     */
    components: Component[];
    /**
     * The content locales that the form's translatable fields hold a value in, and the one that it shows
     * first. Absent from a form without a translatable field.
     */
    locales?: FormLocales;
    /**
     * Whether the record can't be saved as it stands, as a resource's `form_locked` or the form's
     * `disabled_when` decides. The renderer then offers no Save and no save shortcut, since the
     * server refuses the save with a `409`.
     */
    locked?: boolean;
    /**
     * How wide the form is at most. Without it, the form fills the page's content width.
     */
    maxWidth?: Width;
    /**
     * The buttons beside the form's own save that the user may use, in order. Absent without one.
     */
    saveButtons?: SaveButton[];
    /**
     * Whether the form lists the headings of its sections that show above them, as links that
     * jump to each one.
     */
    tableOfContents?: boolean;
}
/**
 * The props of a `QueryBuilder` filter, whose rules the query string carries as
 * `filter[name][..]`: rules keyed by position, each either a constraint's rule,
 * `{constraint, operator, value}`, or an "or" block, `{or: {..}}`, whose groups, keyed by position,
 * are rules of their own. An operator ending in `.inverse` keeps the records that the operator
 * doesn't.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "QueryBuilderProps".
 */
export interface QueryBuilderProps {
    /**
     * What the rules may constrain, in the order the builder offers them.
     */
    constraints: QueryConstraint[];
    /**
     * How deep the tree nests: the builder's own rules are at depth 1, and each "or" block's
     * groups one deeper.
     */
    maxDepth: number;
    /**
     * The most rules that the tree holds, counting each constraint's rule but not the blocks.
     */
    maxRules: number;
}
/**
 * A constraint that a query builder's rule may apply, on a column of the table's model or a
 * relation.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "QueryConstraint".
 */
export interface QueryConstraint {
    /**
     * What kind of value the constraint compares, which picks its input.
     */
    kind: QueryConstraintKind;
    /**
     * What the builder calls it.
     */
    label: string;
    /**
     * The constraint's name in a rule's `constraint`.
     */
    name: string;
    /**
     * The operators that a rule may apply, in the order the builder offers them.
     */
    operators: QueryOperator[];
    /**
     * The choices of a select constraint, in order.
     */
    options?: SelectOption[];
}
/**
 * A layout that shows a table's records on a calendar, from the moment that a column of theirs holds. A record that the user moves writes its columns through `PATCH {panel}/{resource}/{key}/columns/{start}`, with its new end beside the `value`, and one that they resize through `PATCH {panel}/{resource}/{key}/columns/{end}`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Calendar".
 */
export interface Calendar {
    /**
     * The color of the records on the days, `primary` unless set. A record with a `$layoutColor` has that one.
     */
    color?: Color;
    /**
     * The view that opens when the query names none, the month unless set.
     */
    defaultView?: CalendarView;
    /**
     * The model's column that holds when a record ends, which may be null: the moment itself, or the last day for a column of dates.
     */
    end?: string;
    /**
     * The model's column that holds when a record starts, whose value each record carries.
     */
    start: string;
    /**
     * The model's column that names a record, in place of the resource's record title.
     */
    title?: string;
    /**
     * Whether the records keep their place.
     */
    withoutMoves?: boolean;
    /**
     * Whether the columns hold dates, which take whole days.
     */
    withoutTime?: boolean;
    /**
     * Whether the columns hold wall times, which no time zone shifts.
     */
    withoutTimezone?: boolean;
}
/**
 * What a column's closures, such as `tooltip_with` or an editable column's `disabled_with`, give one
 * record's cell. The list's row carries it under `$cells`, and it wins over the column's own
 * props.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "CellState".
 */
export interface CellState {
    /**
     * The color of the cell's value.
     */
    color?: Color;
    /**
     * The ISO 4217 code of the currency of the record's own amount, as in `"JPY"`, which wins over
     * the column's.
     */
    currency?: string;
    /**
     * The text shown, smaller, below the value.
     */
    description?: string;
    /**
     * Whether an editable column's control is disabled in this record's cell, whose write the
     * server refuses.
     */
    disabled?: boolean;
    /**
     * The icon of the cell's value.
     */
    icon?: Icon;
    /**
     * The words of the cell's value where the column's own options don't hold them, as the title
     * of the related record that a relationship select column's value keys.
     */
    label?: string;
    /**
     * The URL that answers the `RecordPeek` of the cell's related record, which a card beside the value
     * shows. Absent where the user may not view the record.
     */
    peek?: string;
    /**
     * The text shown on hover or focus of the cell.
     */
    tooltip?: string;
    /**
     * The URL that the cell's value links to, in place of the row's link.
     */
    url?: string;
}
/**
 * The data of a `ChartWidget`: a value of each dataset per label, or for a scatter or bubble
 * chart, each dataset's points. A pie, doughnut or polar area chart shows its first dataset, a
 * slice per label.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Chart".
 */
export interface Chart {
    /**
     * Whether the viewer may collapse the chart's drawing.
     */
    collapsible?: boolean;
    /**
     * How a line or an area joins its values: with straight lines unless set.
     */
    curve?: Curve;
    /**
     * The series of values, each a line, a set of bars or a pie.
     */
    datasets: ChartDataset[];
    /**
     * What shows in the drawing's place when there are no values.
     */
    emptyState?: WidgetEmptyState;
    /**
     * The chart's filter, whose options the viewer picks from to reload the chart.
     */
    filter?: ChartFilter;
    /**
     * Whether the bars lie along the horizontal axis, with the labels down the side.
     */
    horizontal?: boolean;
    /**
     * The drawing of the empty state's icon.
     */
    iconNodes?: IconNodes;
    /**
     * When the labels are the starts of buckets of time, the span of each bucket. The labels are
     * then ISO 8601 dates, as `2026-12-03`, or for a minute or an hour, times in UTC, as
     * `2026-12-03T10:00:00Z`, which the renderer writes in the page's locale and time zone.
     */
    interval?: Interval;
    /**
     * The labels along the category axis, around a radar, or of a pie's slices.
     */
    labels: string[];
    /**
     * The BCP 47 locale that writes the buckets' dates and the values, as in `"vi-VN"`, rather
     * than the page's formatting locale. The value axis's own `locale` comes first.
     */
    locale?: string;
    /**
     * The tallest the drawing grows, in pixels.
     */
    maxHeight?: number;
    /**
     * Whether the last label's bucket is still in progress, as today's is, which the renderer
     * marks.
     */
    partial?: boolean;
    /**
     * Whether the datasets' values stack on each other rather than stand side by side.
     */
    stacked?: boolean;
    /**
     * How the chart draws its data.
     */
    type: ChartType;
    /**
     * How the value axis writes its numbers.
     */
    yAxis?: NumberFormat;
}
/**
 * A series of a chart, with a value per label, or with points.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ChartDataset".
 */
export interface ChartDataset {
    /**
     * Its color, or the next of the theme's chart colors.
     */
    color?: Color;
    /**
     * The values, one for each label.
     */
    data?: number[];
    /**
     * The series' name, in the legend and the table of values.
     */
    label: string;
    /**
     * The points of a scatter or bubble chart.
     */
    points?: ChartPoint[];
    /**
     * The list of the records behind each value or point, in their order, `null` for one without a
     * list. Absent when none has one that the user may open.
     */
    urls?: (string | null)[];
}
/**
 * A point of a scatter or bubble chart.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ChartPoint".
 */
export interface ChartPoint {
    /**
     * A bubble's size, relative to the other bubbles'.
     */
    r?: number;
    /**
     * Its value along the horizontal axis.
     */
    x: number;
    /**
     * Its value along the vertical axis.
     */
    y: number;
}
/**
 * What a widget shows when it has nothing to show: a heading, with a description, an icon and a
 * link to where its data comes from.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "WidgetEmptyState".
 */
export interface WidgetEmptyState {
    /**
     * The link under the description.
     */
    action?: WidgetLink;
    /**
     * The text under the heading, such as what to do next.
     */
    description?: string;
    /**
     * What has nothing to show, as in "No meetups held yet".
     */
    heading: string;
    /**
     * The icon above the heading.
     */
    icon?: Icon;
}
/**
 * A link of a widget to a page of the panel.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "WidgetLink".
 */
export interface WidgetLink {
    /**
     * The link's text.
     */
    label: string;
    /**
     * Where it leads.
     */
    url: string;
}
/**
 * A chart's filter: the option that the chart shows, and the options that the viewer picks from,
 * which the query string carries as `{widget}[filter]=value`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ChartFilter".
 */
export interface ChartFilter {
    /**
     * The options, in order.
     */
    options: ChartFilterOption[];
    /**
     * The value of the option that the chart shows.
     */
    value: string;
}
/**
 * An option of a chart's filter.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ChartFilterOption".
 */
export interface ChartFilterOption {
    /**
     * What the viewer reads.
     */
    label: string;
    /**
     * What the query string carries.
     */
    value: string;
}
/**
 * The options of a `CheckboxList` with `recordOptions`, which the field-options endpoint answers
 * for one record and request, in the order they are shown. A value that the record holds and that
 * no option shows stays checked.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "CheckboxListOptions".
 */
export interface CheckboxListOptions {
    /**
     * The values of the options that show but can't be checked, which the server refuses unless the
     * record holds them.
     */
    disabledOptions?: string[];
    /**
     * The options shown under a heading, after `options`.
     */
    optionGroups?: OptionGroup[];
    /**
     * The options without a heading.
     */
    options?: SelectOption[];
}
/**
 * A plugin's table column, which its renderer package registers under its `component`: the props that every column has, typed, and its own beside them, the extension point of the column union. Its name is none of the built-ins', and it has no `custom` key.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "OpenColumn".
 */
export interface OpenColumn {
    /**
     * How the header and the cells align their content. It defaults to the start.
     */
    alignment?: Alignment;
    /**
     * The place the column takes on a record's card, or none to leave it off the card.
     */
    card?: CardRole;
    /**
     * The name that the plugin registers the column under.
     */
    component: string;
    custom?: never;
    /**
     * Whether the column takes the width that the others leave, in the table and in a split.
     */
    grow?: boolean;
    /**
     * Text shown on hover or focus of the header.
     */
    headerTooltip?: string;
    /**
     * The header's text.
     */
    label: string;
    /**
     * The column the cell shows, which is also the record's key.
     */
    name: string;
    /**
     * Whether the table's search looks in the column.
     */
    searchable: boolean;
    /**
     * Whether the column has a search of its own under its header, `search_columns[name]=..`.
     */
    searchableIndividually?: boolean;
    /**
     * Whether the header sorts the table by the column.
     */
    sortable: boolean;
    /**
     * Whether the user can hide and show the column.
     */
    toggleable: boolean;
    /**
     * The props of every column that the table lays out, as `ColumnBase` describes them.
     */
    toggledHiddenByDefault?: boolean;
    /**
     * Where the cells' content sits within the height of their rows. It defaults to the middle.
     */
    verticalAlignment?: VerticalAlignment;
    /**
     * The size of the table's container from which the column shows. Below it, the column is hidden.
     */
    visibleFrom?: ContainerSize;
    /**
     * The column's CSS width, as in `"1%"` or `"12rem"`.
     */
    width?: string;
    /**
     * Whether the header wraps onto more lines rather than widen the column.
     */
    wrapHeader?: boolean;
    [k: string]: unknown;
}
/**
 * A heading over some of a table's columns, which shows above their own headers.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ColumnGroup".
 */
export interface ColumnGroup {
    /**
     * How the heading aligns over its columns. It defaults to the center.
     */
    alignment?: Alignment;
    /**
     * The names of the columns under the heading, in order.
     */
    columns: string[];
    /**
     * The heading's text.
     */
    label: string;
    /**
     * Whether the heading wraps onto more lines rather than widen its columns.
     */
    wrapHeader?: boolean;
}
/**
 * A table filter whose control a component of the host's asset module renders, as `CustomField`
 * is a field. The component writes the filter's value, an object of the fields of the filter's
 * typed input, which the list's query string carries as `filter[name][key]=value`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "CustomFilter".
 */
export interface CustomFilter {
    /**
     * Whether the filter shows whatever the user chose.
     */
    alwaysOn?: boolean;
    /**
     * The name that the host's asset module registers the component under.
     */
    component: string;
    /**
     * Always `filter`.
     */
    custom: 'filter';
    /**
     * The filter's label, which names the component's control.
     */
    label: string;
    /**
     * The filter's key in `filter[name]`.
     */
    name: string;
    /**
     * Whether the list shows the filter as a button of its own beside its search, which applies as it changes. A table has at most three.
     */
    promoted?: boolean;
    /**
     * The host's own props, as the component's `<name>.schema.json` describes them: an extension point that the plugin conformance check validates.
     */
    props: unknown;
}
/**
 * A dashboard of the panel: its widgets, and the form of the filters that they read, which the
 * query string carries as `filters[name]`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Dashboard".
 */
export interface Dashboard {
    /**
     * The columns that the widgets lay out in, each spanning one unless it sets its `columnSpan`. An empty object leaves them to the renderer, which fills every row.
     */
    columns: ResponsiveCount;
    /**
     * The form of the dashboard's filters, when it has any.
     */
    filters?: Form;
    /**
     * Whether the filters open in a modal from the page's header, rather than above the widgets.
     */
    filtersInModal?: boolean;
    /**
     * The actions in the dashboard's header that the user sees, which run on no record.
     */
    headerActions?: ActionItem[];
    /**
     * How the user arranges the widgets, in a panel that keeps dashboard layouts, unless the dashboard
     * opts out or nobody is logged in.
     */
    layout?: DashboardLayout;
    /**
     * Whether the browser remembers the filters that the user applied last, which a visit without
     * filters in its query string returns to.
     */
    persistFilters?: boolean;
    /**
     * The dashboard's heading and title.
     */
    title: string;
    /**
     * The dashboard's URL, the panel's own for its home dashboard, under which its filters' options
     * load (`{url}/fields/{field}/options`) and its header actions run (`{url}/actions/{name}`).
     */
    url: string;
    /**
     * The schema version, always `VERSION`.
     */
    v: Version;
    /**
     * The widgets, in order. With a `layout`, those that the user shows, in the user's order and widths.
     */
    widgets: Widget[];
}
/**
 * How a user arranges a dashboard: the widgets that they may add to it, and where a change goes.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "DashboardLayout".
 */
export interface DashboardLayout {
    /**
     * The widgets that the dashboard offers and doesn't show, in their declared order.
     */
    hidden: Widget[];
    /**
     * Whether the user has a layout of their own, which `DELETE {url}` drops.
     */
    customized?: boolean;
    /**
     * The URL that takes a `DashboardLayoutWrite` by `PUT`, and `DELETE` to go back to the declared
     * layout. Both answer with a redirect to the page that sent them.
     */
    url: string;
}
/**
 * A widget of the dashboard, or of the header or footer of a resource's page. Its data is the
 * page prop `widget:{name}`, which loads right after the page, in a group of its own, unless the
 * widget is eager.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Widget".
 */
export interface Widget {
    /**
     * How many of the page's widget columns it spans, one unless set.
     */
    columnSpan?: ResponsiveColumnSpan;
    /**
     * The component that renders it: `StatsOverviewWidget`, `ChartWidget`, `TableWidget`,
     * `CalendarWidget`, or the name that the host's asset module registers a custom widget under.
     */
    component: string;
    /**
     * The text under the heading.
     */
    description?: string;
    /**
     * Whether its data comes with the page rather than right after it.
     */
    eager?: boolean;
    /**
     * The widget's heading.
     */
    heading?: string;
    /**
     * The widget's key, which names its page prop `widget:{name}`.
     */
    name: string;
    /**
     * The height in pixels of the placeholder that holds the widget's place while its data loads,
     * rather than the one its component takes.
     */
    placeholderHeight?: number;
    /**
     * How often its data reloads, in milliseconds. A widget whose prop is live needs it only while the panel's socket isn't
     * open.
     */
    pollingInterval?: number;
    /**
     * The size of the dashboard's grid from which the widget shows, so that a narrower one leaves it out.
     */
    visibleFrom?: ContainerSize;
    /**
     * Whether its data loads once the widget scrolls into view, as a chart's does, rather than right
     * after the page.
     */
    whenVisible?: boolean;
}
/**
 * A widget that a dashboard layout shows.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "DashboardLayoutWidget".
 */
export interface DashboardLayoutWidget {
    /**
     * The width that the user chose, or none to keep the one that the widget has.
     */
    columnSpan?: ColumnSpan;
    /**
     * The widget's `name`.
     */
    name: string;
}
/**
 * The JSON body that arranges a dashboard for its user. A name that the dashboard doesn't have, or
 * that the user may not see, is left out without a word. A name in it twice is refused.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "DashboardLayoutWrite".
 */
export interface DashboardLayoutWrite {
    /**
     * The names of the widgets that it doesn't show.
     *
     * @maxItems 200
     */
    hidden: string[];
    /**
     * The widgets that it shows, in their order.
     *
     * @maxItems 200
     */
    widgets: DashboardLayoutWidget[];
}
/**
 * A column a table is sorted by when its query asks for no sort, or the group it is grouped by
 * when its query names none, and the direction.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "DefaultSort".
 */
export interface DefaultSort {
    /**
     * The name of the column the table is sorted by, or of the group.
     */
    column: string;
    /**
     * Whether the sort runs from the highest value down.
     */
    descending: boolean;
}
/**
 * A host's component in the place of a table's empty state, by the name that its asset module
 * registers it under, as a render hook's component.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "EmptyStateComponent".
 */
export interface EmptyStateComponent {
    /**
     * The name that the asset module registers the component under.
     */
    component: string;
    /**
     * What the component receives as `props`.
     */
    props: unknown;
}
/**
 * What an entry's closures, such as `tooltip_with`, give one record's value. The record carries it under
 * `$entries`, and it wins over the entry's own props.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "EntryState".
 */
export interface EntryState {
    /**
     * The color of the value, in place of the entry's colors by value.
     */
    color?: Color;
    /**
     * The icon of the value, in place of the entry's icons by value.
     */
    icon?: Icon;
    /**
     * The text shown on hover or focus of the value.
     */
    tooltip?: string;
}
/**
 * A column that an export may write, which the dialog offers as a checkbox.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ExportColumn".
 */
export interface ExportColumn {
    /**
     * The column's header in the file.
     */
    label: string;
    /**
     * The column's name, which the request's `columns` lists.
     */
    name: string;
    /**
     * Whether the dialog starts with the column checked.
     */
    selected?: boolean;
}
/**
 * An export of a list's records, whose dialog chooses its columns and its kind of file.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Exporter".
 */
export interface Exporter {
    /**
     * The columns that the file may have, in its order.
     */
    columns: ExportColumn[];
    /**
     * The names of the kinds of file that the renderer doesn't name, by ID, as a plugin's
     * `json-lines` is "JSON Lines".
     */
    formatLabels?: {
        [k: string]: string;
    };
    /**
     * The IDs of the kinds of file that the dialog offers, the first chosen until the user picks
     * another: `csv` and `xlsx`, which the renderer names, and a host's or a plugin's own.
     */
    formats: ExportFormat[];
    /**
     * The labels of the choices that the options' selects start with by their defaults.
     */
    optionLabels?: OptionLabels;
    /**
     * The components of the options that the dialog asks for under the columns and the kinds of file,
     * whose values the request sends as `options`.
     */
    options?: Component[];
}
/**
 * What a live field's `after_state_updated` changed in how the page shows one field. A key that it
 * left out keeps what the schema and the field's conditions show.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FieldPatch".
 */
export interface FieldPatch {
    /**
     * Whether the page shows the field disabled.
     */
    disabled?: boolean;
    /**
     * Whether the page hides the field.
     */
    hidden?: boolean;
    /**
     * The options that the select offers.
     */
    options?: SelectOption[];
    /**
     * Whether the page shows the field required.
     */
    required?: boolean;
}
/**
 * A plugin's table filter, which its renderer package registers under its `component`: the props that every filter has, typed, and its own beside them, the extension point of the filter union. Its name is none of the built-ins', and it has no `custom` key.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "OpenFilter".
 */
export interface OpenFilter {
    /**
     * Whether the filter shows whatever the user chose, which `always_visible` sets. Once one of a
     * table's filters does, each of the others shows as the user adds it, or while it filters the list.
     */
    alwaysOn?: boolean;
    /**
     * The name that the plugin registers the filter under.
     */
    component: string;
    custom?: never;
    /**
     * The filter's label.
     */
    label: string;
    /**
     * The filter's key in `filter[name]`.
     */
    name: string;
    /**
     * Whether the list shows the filter as a button of its own beside its search, which applies as it changes. A table has at most three.
     */
    promoted?: boolean;
    [k: string]: unknown;
}
/**
 * What a filter's form holds for the value that the query gives it.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FilterForm".
 */
export interface FilterForm {
    /**
     * The labels of the records that the form's relationship selects hold, by field.
     */
    optionLabels: OptionLabels;
    /**
     * The values as the form's fields write them, by field: a number for a number field, whose
     * text the query string carries. A field that the query leaves out has none.
     */
    values: {
        [k: string]: unknown;
    };
}
/**
 * A chip above a list that says what a custom filter keeps, which the filter's `indicators` give
 * for its value.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FilterIndicator".
 */
export interface FilterIndicator {
    /**
     * The field of the filter's form that removing the chip clears.
     */
    field?: string;
    /**
     * What the chip says.
     */
    label: string;
    /**
     * Whether the chip offers to remove what it says: the field it names, or else the whole
     * filter.
     */
    removable?: boolean;
}
/**
 * A grid of a table's filters.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FiltersFormGrid".
 */
export interface FiltersFormGrid {
    /**
     * How many columns the filters take at each size of their container.
     */
    columns: ResponsiveCount;
    /**
     * The names of the filters, in order.
     */
    filters: string[];
}
/**
 * A section of a table's filters, under a heading.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FiltersFormSection".
 */
export interface FiltersFormSection {
    /**
     * Whether the heading folds the section away.
     */
    collapsible?: boolean;
    /**
     * How many columns the filters take at each size of their container, one without it.
     */
    columns?: ResponsiveCount;
    /**
     * The text under the heading.
     */
    description?: string;
    /**
     * The names of the filters, in order.
     */
    filters: string[];
    /**
     * The section's heading.
     */
    heading: string;
}
/**
 * What a live field's `after_state_updated` or a wizard step's `after_validation` changed in its
 * form, which the form merges into what the user sees: the values it set, and what it changed in
 * how the page shows each field.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FormStatePatch".
 */
export interface FormStatePatch {
    /**
     * What changed in how the page shows each field, by field, or by the path of an item's field, as
     * `sections.1.data.title`.
     */
    fields?: {
        [k: string]: FieldPatch;
    };
    /**
     * The drawings of the icons that the fields' options name.
     */
    iconNodes?: IconNodes;
    /**
     * The lists that the hook added items to or removed some from, by field, or by the path of an
     * item's list. Each names its items in order, by the place that an item had in the state that the
     * browser sent, or `null` for an added one. That one starts at its fields' defaults, as an item
     * that the user adds does. The paths here, in `state` and in `fields` name an item by the place it
     * has after the change.
     */
    items?: {
        [k: string]: (number | null)[];
    };
    /**
     * The values set, by field, or by the path of an item's field, as the fields submit them.
     */
    state?: {
        [k: string]: unknown;
    };
}
/**
 * A message shown to the user as a toast, such as "Saved", or kept in their notifications.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Notification".
 */
export interface Notification {
    /**
     * The links under the body, such as "View" for the record that the notification is about.
     */
    actions?: Action[];
    /**
     * The text under the heading.
     */
    body?: string;
    /**
     * The body as HTML, which the server rendered from Markdown and sanitized, instead of `body`.
     */
    bodyHtml?: string;
    /**
     * The color that tints the notification's background, which has none unless set.
     */
    color?: Color;
    /**
     * How long the toast shows, which defaults to the renderer's.
     */
    duration?: NotificationDuration;
    /**
     * The icon beside the title, instead of the status's.
     */
    icon?: Icon;
    /**
     * The icon's color, which defaults to the status's.
     */
    iconColor?: Color;
    /**
     * The drawings of the icons that the notification names, when it arrives on its own rather than in
     * a list, which carries its notifications'.
     */
    iconNodes?: IconNodes;
    /**
     * The ID of the request that failed on the server, which each line that it wrote to the server's log has.
     */
    requestId?: string;
    /**
     * How the notification shows: its color and icon.
     */
    status: Status;
    /**
     * The notification's heading.
     */
    title: string;
}
/**
 * A value with how the renderer writes it, in the reader's locale and a moment in their time zone.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "FormattedValue".
 */
export interface FormattedValue {
    /**
     * How the renderer writes the value.
     */
    format: ValueFormat;
    /**
     * A timestamp under `moment`, a count of bytes under `bytes` and of seconds under `duration`.
     */
    value: number | string;
}
/**
 * The icons that an `IconPicker` finds for a search, which the field-options endpoint answers a page
 * at a time.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "IconOptions".
 */
export interface IconOptions {
    /**
     * The drawings of the icons.
     */
    iconNodes: IconNodes;
    /**
     * The icons, the closest matches first.
     */
    icons: Icon[];
    /**
     * How many icons the search finds over every page.
     */
    total: number;
}
/**
 * A column that an import writes, which the dialog maps to a column of the file.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "ImportColumn".
 */
export interface ImportColumn {
    /**
     * The value that the example CSV file shows for the column.
     */
    example?: string;
    /**
     * More headers that the dialog maps to the column, beside its label and name, ignoring case.
     */
    guesses?: string[];
    /**
     * The column's label, which the dialog matches the file's headers with.
     */
    label: string;
    /**
     * The record attribute that the column writes, the key of the request's `mapping`.
     */
    name: string;
    /**
     * Whether the import needs a column of the file for it.
     */
    requiredMapping?: boolean;
}
/**
 * An import of a list's records from a CSV file or an Excel workbook, whose dialog maps the file's
 * columns to the importer's. `GET {panel}/{resource}/imports/example` downloads a CSV file of its
 * columns' labels and examples.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Importer".
 */
export interface Importer {
    /**
     * The columns that the import writes, in the dialog's order.
     */
    columns: ImportColumn[];
    /**
     * The encoding of a CSV file that has no byte order mark and isn't UTF-8, by its name in the
     * WHATWG Encoding Standard in small letters, such as `windows-1258`. Such a file is in
     * `windows-1252` without it.
     */
    csvEncoding?: string;
    /**
     * The rows above the header, such as a sheet's title, which the dialog skips as the import does
     * before it reads the header's cells. Blank rows count for nothing.
     */
    headerOffset?: number;
    /**
     * The most rows that a file may hold.
     */
    maxRows: number;
    /**
     * The labels of the choices that the options' selects start with by their defaults.
     */
    optionLabels?: OptionLabels;
    /**
     * The components of the options that the dialog asks for under the file's columns. The request
     * sends their values as `options`, a JSON object as text, since its body holds the file.
     */
    options?: Component[];
}
/**
 * How a page refreshes what it shows when records change: by default it offers a refresh, and
 * with `auto` it refreshes at once.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Live".
 */
export interface Live {
    /**
     * Whether the page refreshes at once, rather than offering a refresh.
     */
    auto?: boolean;
}
/**
 * The modal of a `Select`'s option form: the form of the related resource that creates a record
 * to choose, or edits the chosen one, as the user may see it, which the field's option-form
 * endpoint serves.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "OptionForm".
 */
export interface OptionForm {
    /**
     * The signed URLs that download the files of the edited record's `downloadable` fields, under their original names where the field keeps them.
     */
    downloadUrls: FileUrls;
    /**
     * The files of the edited record's `openable` fields that the user may open, for the renderer to show over the page. Absent where no field is `openable`.
     */
    fileDetails?: FileDetailsByPath;
    /**
     * The URLs of the files that the edited record's file fields hold.
     */
    fileUrls: FileUrls;
    /**
     * The form.
     */
    form: Form;
    /**
     * The modal's heading, such as "Create tag".
     */
    heading: string;
    /**
     * The drawings of the icons that the form names.
     */
    iconNodes?: IconNodes;
    /**
     * The labels of the choices that the form starts with: the edited record's, or a create's defaults.
     */
    optionLabels: OptionLabels;
    /**
     * The record that the form edits, by field, without the fields that the user may not see, and its version as `$version`, or
     * none for a create.
     */
    record?: {} | null;
    /**
     * The route key of the record that the form edits, which its file fields upload for, or none
     * for a create.
     */
    recordKey?: string;
    /**
     * The related resource's slug, which the form's file fields upload for.
     */
    resource: string;
    /**
     * The related resource's URL, under which the form's own relationship selects search.
     */
    resourceUrl: string;
}
/**
 * A page of the panel besides the resources', such as its settings: a form of fields, entries and
 * layouts, which it submits when it has a submit handler, and the actions in its header.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Page".
 */
export interface Page {
    /**
     * The page's form, of fields, entries and layouts.
     */
    form: Form;
    /**
     * The actions in the page's header that the user sees, which run on no record, or on the record of a record page
     * as `actionRecord` names it.
     */
    headerActions?: ActionItem[];
    /**
     * How wide the page's content is at most, or the panel's `maxContentWidth`.
     */
    maxContentWidth?: Width;
    /**
     * The URL segment of the page, under the panel's path.
     */
    slug: string;
    /**
     * The line under the page's heading, when it has one.
     */
    subheading?: string;
    /**
     * Whether the page submits its form. A page that doesn't shows its form read-only.
     */
    submit?: boolean;
    /**
     * Why the user may not submit the page's form, which shows above the form, read-only and without
     * its submit button, when the page submits but its `authorize_submit` denies the user.
     */
    submitDenial?: string;
    /**
     * The label of the form's submit button, which says what submitting does: "Save changes" when
     * the page sets none.
     */
    submitLabel?: string;
    /**
     * The page's heading and title.
     */
    title: string;
    /**
     * The schema version, always `VERSION`.
     */
    v: Version;
}
/**
 * What a page shows above its content in place of its defaults, each part that is set: the title
 * of the browser's tab, the heading, which follows the title unless set, the line under the
 * heading, and the page's own breadcrumb, the last.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "PageHeading".
 */
export interface PageHeading {
    /**
     * The last breadcrumb, which names the page.
     */
    breadcrumb?: string;
    /**
     * The page's heading.
     */
    heading?: string;
    /**
     * The line under the heading.
     */
    subheading?: string;
    /**
     * The title of the browser's tab, and the heading unless the heading is set.
     */
    title?: string;
}
/**
 * What each record action is on each record of a table's page, by route key, then by action
 * name. A record doesn't show an action that it has no state for.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "RecordActionStates".
 */
export interface RecordActionStates {
    [k: string]: {
        [k: string]: RecordActionState;
    };
}
/**
 * What the modal of a simple resource's list starts from: blank, for a create, with the labels of
 * the records that its relationship selects start with, or the record that it edits, without the
 * fields that the user may not see, with the labels and the files that its fields hold, and the
 * form of a locked record, which the modal shows read-only.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "RecordModal".
 */
export interface RecordModal {
    /**
     * The signed URLs that download the files of the record's `downloadable` fields, under their original names where the field keeps them.
     */
    downloadUrls: FileUrls;
    /**
     * The files of the record's `openable` fields that the user may open, for the renderer to show over the page. Absent where no field is `openable`.
     */
    fileDetails?: FileDetailsByPath;
    /**
     * The URLs of the files that the record's file fields hold.
     */
    fileUrls: FileUrls;
    /**
     * The form of a record that the resource's `form_locked` locks, every field read-only.
     */
    lockedForm?: Form;
    /**
     * The labels of the records that the form's relationship fields hold.
     */
    optionLabels: OptionLabels;
    /**
     * The record that the modal edits, or none for a create.
     */
    record?: ResourceRecord;
}
/**
 * A model managed by a panel.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Resource".
 */
export interface Resource {
    /**
     * How many milliseconds the edit page waits after the user's last change before it saves the
     * form on its own, when the resource autosaves.
     */
    autosave?: number;
    /**
     * The pages above the resource's own, which its breadcrumbs start with: the cluster that it
     * joins, the list and the record of a nested resource's parent, and for a lens the resource's
     * list. A nested resource's `slug` is its path under the panel, below its parent record's, such
     * as `meetups/12/agenda-items`.
     */
    breadcrumbs?: Breadcrumb[];
    /**
     * The create and edit form.
     */
    form: Form;
    /**
     * Whether the create and edit pages keep the form's buttons in a bar at the bottom of the
     * window, which says whether the form has unsaved changes.
     */
    formActionsAreSticky?: boolean;
    /**
     * The drawings of the icons that the schema names.
     */
    iconNodes?: IconNodes;
    /**
     * What the View page shows of a record, when the resource has an infolist, rather than its
     * form read-only.
     */
    infolist?: Infolist;
    /**
     * The name of the lens whose table the list shows in place of the resource's own, such as
     * `top-writers`: present on the lens's page alone. What the list asks for goes under
     * `{slug}/lenses/{lens}`, and the pages of its records stay under `slug`.
     */
    lens?: string;
    /**
     * How wide the content of the resource's pages is at most, or the panel's `maxContentWidth`.
     */
    maxContentWidth?: Width;
    /**
     * What one record is called, such as "blog post".
     */
    modelLabel: string;
    /**
     * The label of the resource's link in the sidebar, such as "Blog Posts".
     */
    navigationLabel: string;
    /**
     * Whether the assistant may read the resource's records, so that its pages offer themselves to a
     * message.
     */
    openToAi?: boolean;
    /**
     * What the records are called, such as "blog posts".
     */
    pluralModelLabel: string;
    /**
     * The column whose value identifies a record in the resource's URLs, such as `id` or `slug`.
     */
    recordRouteKeyName: string;
    /**
     * The attribute that names a record in titles and messages, when the resource has one.
     */
    recordTitleAttribute?: string;
    /**
     * The URL segment of the resource's pages, such as `blog-posts`.
     */
    slug: string;
    /**
     * The list page's table.
     */
    table: Table;
    /**
     * The schema version, always `VERSION`.
     */
    v: Version;
    /**
     * Whether a record's pages lead to no previous or next record, so that a link from the list to one
     * leaves out the list's query.
     */
    withoutRecordNavigation?: boolean;
}
/**
 * The list page of a resource.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Table".
 */
export interface Table {
    /**
     * Whether the per-page selector offers "All", the page size of `maxSelectableRecords`, which
     * `paginationPageOptions` then holds.
     */
    allPaginationPageOption?: boolean;
    /**
     * The board that the list offers beside its rows, which `?layout=board` shows.
     */
    board?: Board;
    /**
     * The calendar that the list offers beside its rows, which `?layout=calendar` shows.
     */
    calendar?: Calendar;
    /**
     * Whether the browser sorts and searches the records, which the list receives all at once, up
     * to `maxSelectableRecords`, while its filters and tabs still ask the server. The browser sums up
     * the records that its search leaves: all of them when the list holds every match, else its own.
     */
    clientSide?: boolean;
    /**
     * Whether lines part the columns as they part the rows.
     */
    columnBorders?: boolean;
    /**
     * The headings over groups of the columns.
     */
    columnGroups?: ColumnGroup[];
    /**
     * The columns, in order.
     */
    columns: Column[];
    /**
     * How each record lays its columns out as a card, rather than as a row of cells, on every
     * screen. The table then has no header, and sorts through a select.
     */
    columnsLayout?: ColumnLayout[];
    /**
     * How many cards of the columns layout show side by side at each size of their container, one without it.
     */
    contentGrid?: ResponsiveCount;
    /**
     * The most records that the list counts: past it, the total reads as this many and more, and
     * the list has no last page.
     */
    countLimit?: number;
    /**
     * Whether the create page offers "Create and add another".
     */
    createAnother?: boolean;
    /**
     * The group of a list whose query names none.
     */
    defaultGroup?: DefaultSort;
    /**
     * The page size of a request that asks for none, or for one that isn't offered.
     */
    defaultPaginationPageOption: number;
    /**
     * The sort of a list whose query asks for none.
     */
    defaultSort?: DefaultSort;
    /**
     * The levels of the default sort after `defaultSort`, which order the records that it orders
     * alike, in turn.
     */
    defaultSortThen?: DefaultSort[];
    /**
     * The tab that is open until the user opens another, rather than the first.
     */
    defaultTab?: string;
    /**
     * Whether the filters wait for an Apply button rather than filtering the list as each changes.
     * Without it, the filters of a popover, a modal and a sheet wait, and those beside the list
     * don't.
     */
    deferFilters?: boolean;
    /**
     * How dense the rows are until the viewer chooses, compact without one.
     */
    density?: TableDensity;
    /**
     * The text under the table's heading.
     */
    description?: string;
    /**
     * The names of the list page's header actions that the empty state offers.
     */
    emptyStateActions?: string[];
    /**
     * A host's component in the place of the empty state.
     */
    emptyStateComponent?: EmptyStateComponent;
    /**
     * The text under the empty state's heading.
     */
    emptyStateDescription?: string;
    /**
     * What the list says when it has no records at all, rather than none that match.
     */
    emptyStateHeading?: string;
    /**
     * The icon of the empty state.
     */
    emptyStateIcon?: Icon;
    /**
     * Whether expanding a row collapses the one expanded before.
     */
    expandSingle?: boolean;
    /**
     * What an expanded row shows of its record, whose entries load as the row expands.
     */
    expansion?: Infolist;
    /**
     * The export of the list's records, or of the selected ones, which the built-in `export`
     * action's dialog chooses the columns and the kind of file of. Absent for a user who may not export, and where the resource doesn't place the action.
     */
    exporter?: Exporter;
    /**
     * Whether the pages' links lead to the first and the last page as well.
     */
    extremePaginationLinks?: boolean;
    /**
     * The filters, read from `filter[name]=value`.
     */
    filters: Filter[];
    /**
     * How many columns of equal width the filters take at each size of their container, each with
     * its label above its control. Unless the table sets them, as many of four columns as keep 14rem
     * each: one in a popover, a sheet or an aside, and up to four above a wide table.
     */
    filtersFormColumns: ResponsiveCount;
    /**
     * How tall the filters' popover or modal grows before it scrolls, a CSS length such as `32rem`.
     */
    filtersFormMaxHeight?: string;
    /**
     * How the filters form lays the filters out in grids and sections, by name. The filters that
     * no part names follow them, in the form's own columns.
     */
    filtersFormSchema?: FiltersFormComponent[];
    /**
     * How wide the filters' popover or modal is at most, set on every table: unless the table sets a
     * width, `sm` for a popover and `lg` for a modal. The filters' columns follow the width it
     * leaves them.
     */
    filtersFormWidth?: Width;
    /**
     * Where the filters show: behind a Filters button that counts the active ones and opens a
     * popover, a bottom sheet on a phone, unless the table sets another layout.
     */
    filtersLayout: FiltersLayout;
    /**
     * The groups that the user may group the records by, `group=name`, each of which keeps its
     * records together under a row of its own.
     */
    groups?: TableGroup[];
    /**
     * The actions in the table's header, such as create.
     */
    headerActions: ActionItem[];
    /**
     * The heading above the table.
     */
    heading?: string;
    /**
     * The import that writes the list's records from a CSV file, which the built-in `import` action
     * opens wherever the resource places it. Absent for a user who may not import, and where the resource doesn't place the action.
     */
    importer?: Importer;
    /**
     * Whether the list pages by cursor and loads the next page as its end scrolls into view, the
     * records of each joining those above them.
     */
    infiniteScroll?: boolean;
    /**
     * Whether the list loads its records after its page, which paints the table's frame and
     * placeholders of its rows at once, for a table whose query is slow.
     */
    lazyLoaded?: boolean;
    /**
     * Refreshes the records as they change.
     */
    live?: Live;
    /**
     * The content locales of a table with translatable columns, which a switcher above it offers.
     * The query's `locale` names the one that the columns show.
     */
    locales?: FormLocales;
    /**
     * The most records that a bulk action runs on during the request. The list offers to select every
     * matching record only when one of its bulk actions runs on that many.
     */
    maxSelectableRecords: number;
    /**
     * The page sizes that the per-page selector offers, the only ones a request may ask for.
     */
    paginationPageOptions: number[];
    /**
     * How often the list reloads its records, in milliseconds: once a second at most. A list whose props are live needs it only
     * while the panel's socket isn't open.
     */
    pollingInterval?: number;
    /**
     * Whether the list offers its viewer to pause and resume the polling, which the browser keeps
     * per user.
     */
    pollingToggle?: boolean;
    /**
     * Whether the table is read-only for the user: it offers no actions, and the server refuses
     * a run of one.
     */
    readOnly?: boolean;
    /**
     * The actions on each row. A resource, a relation manager or a record store that declares none has one
     * menu, a group without a label, of Edit where its records have a form to edit them in, and Delete where
     * they can be deleted.
     */
    recordActions: ActionItem[];
    /**
     * Where the row actions show, after the other columns without one.
     */
    recordActionsPosition?: RecordActionsPosition;
    /**
     * What a click on a row does: it opens the row's URL without one.
     */
    recordClick?: RecordClick;
    /**
     * Whether the user may put the records in order, which the list sends to
     * `POST {panel}/{resource}/reorderings` as `keys`, the route keys of every record in their new order, and
     * `key`, that of the one that the user moved. In a `tree` it sends that one alone, as `key`, `parent`, null
     * for the top, and `before`, the sibling that it goes before, null for the last place, beside the record's
     * `version`, which a move to another parent needs.
     */
    reorderable?: boolean;
    /**
     * How long the search input waits after the last keystroke before it searches, in
     * milliseconds: 500 without one.
     */
    searchDebounce?: number;
    /**
     * The labels that the search input's default placeholder names, in order, when they aren't
     * those of the columns marked `searchable`: the table also searches model columns that no
     * column shows, or, empty, it searches through a method of the resource's.
     */
    searchLabels?: string[];
    /**
     * Whether the search input searches only as it loses the focus or the user presses Enter,
     * rather than as the user types.
     */
    searchOnBlur?: boolean;
    /**
     * The search input's placeholder, in the place of the default that names the searched columns.
     */
    searchPlaceholder?: string;
    /**
     * Whether the table can be searched: it has a column to search in. Otherwise the page shows no
     * search input.
     */
    searchable?: boolean;
    /**
     * Whether the list leaves out the offer to select every matching record.
     */
    selectCurrentPageOnly?: boolean;
    /**
     * Whether the rows can be selected without a bulk action that allows them, for the record
     * actions that read the selection.
     */
    selectable?: boolean;
    /**
     * Whether every other row is tinted, which helps the eye follow a wide row.
     */
    striped?: boolean;
    /**
     * The tabs above the list, each of which keeps the records it matches. The `tab` query string
     * names the open one, and the first is open without it.
     */
    tabs?: TableTab[];
    /**
     * The actions on the selected rows, above the table.
     */
    toolbarActions: ActionItem[];
    /**
     * Shows each record under its parent, a record of the same list, while the list is in its own order
     * with no search, filter or tab, as `recordParents` then tells of the page.
     */
    tree?: TableTree;
    /**
     * Whether the list shows its records on one page, of up to `maxSelectableRecords`, with no
     * page sizes, and previous and next only when more records match.
     */
    withoutPagination?: boolean;
    /**
     * Whether the browser forgets the list's search, filters, sort and page once the user leaves
     * it, rather than returning to them.
     */
    withoutQueryPersistence?: boolean;
    /**
     * Whether a phone shows the table's rows as rows of cells, which scroll sideways, rather than
     * as cards of label and value pairs.
     */
    withoutStackedOnMobile?: boolean;
}
/**
 * A group that a table's records may be grouped by: its records follow each other, in the group's
 * order, under a row that names their group.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "TableGroup".
 */
export interface TableGroup {
    /**
     * Whether each collapsible group starts collapsed.
     */
    collapsed?: boolean;
    /**
     * Whether each group's row collapses and expands its records.
     */
    collapsible?: boolean;
    /**
     * Whether the groups are days, whose titles are ISO 8601 dates that the renderer shows in the
     * panel's locale.
     */
    date?: boolean;
    /**
     * Whether choosing the group orders the groups from the highest value down, as the days of a
     * queue newest first.
     */
    descending?: boolean;
    /**
     * The group's text in the list's grouping control, as in "Stage".
     */
    label: string;
    /**
     * The group's value in the `group` query string.
     */
    name: string;
}
/**
 * A tab above a list, which keeps the records that its filters match.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "TableTab".
 */
export interface TableTab {
    /**
     * The color of the tab's badge, gray without one.
     */
    badgeColor?: Color;
    /**
     * Whether the tab shows how many records it keeps, which the list page's `tabCounts` holds.
     */
    badgeCount?: boolean;
    /**
     * The icon before the tab's text.
     */
    icon?: Icon;
    /**
     * The tab's text.
     */
    label: string;
    /**
     * The tab's value in the `tab` query string.
     */
    name: string;
}
/**
 * A table whose records nest under one another, by a column that holds the key of each record's parent.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "TableTree".
 */
export interface TableTree {
    /**
     * The most levels that a move may make, counted from 1 for the records without a parent. Records
     * that are deeper already still show.
     */
    maxDepth?: number;
}
/**
 * The form of a custom block, which its modal shows.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "RichEditorBlockForm".
 */
export interface RichEditorBlockForm {
    /**
     * The block's form.
     */
    form: Form;
    /**
     * The modal's heading: the block's label.
     */
    heading: string;
    /**
     * The drawings of the icons that the form names.
     */
    iconNodes?: IconNodes;
}
/**
 * A custom block's config as the server validated it, and the HTML that the editor previews it
 * with, which the block renders.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "RichEditorBlockPreview".
 */
export interface RichEditorBlockPreview {
    /**
     * The config, which the content stores as the block's `data-config`.
     */
    config: {};
    /**
     * The block's preview, HTML that the application renders and trusts.
     */
    preview: string;
}
/**
 * The table that a `Select` with `tableSelect` opens in a modal: the related resource's schema, as
 * the user may see it, and a page of the records that the select offers, which the field's table
 * endpoint serves for the table's query.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "SelectTable".
 */
export interface SelectTable {
    /**
     * The option of each record of the page, in the page's order: the value that choosing the record
     * writes, and how the select shows it.
     */
    options: SelectOption[];
    /**
     * The table's search, sort, filters, tab and page.
     */
    query: TableQuery;
    /**
     * The drawings of the icons that the records' cells name, from the closures of the columns.
     */
    recordIconNodes?: IconNodes;
    /**
     * The page of records that the table's query asks for.
     */
    records: Records;
    /**
     * The related resource, without its form, its infolist and its actions.
     */
    resource: Resource;
}
/**
 * One labelled figure of a stats overview.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "Stat".
 */
export interface Stat {
    /**
     * The points of a sparkline under the figure.
     */
    chart?: number[];
    /**
     * The color of the sparkline.
     */
    chartColor?: Color;
    /**
     * The color of the description and of the sparkline, unless they set their own, and of the target's bar,
     * unless its thresholds do.
     */
    color?: Color;
    /**
     * How the value compares with the one of the period before it.
     */
    comparison?: StatComparison;
    /**
     * The text under the value.
     */
    description?: string;
    /**
     * The color of the description and its icon.
     */
    descriptionColor?: Color;
    /**
     * The icon beside the description.
     */
    descriptionIcon?: Icon;
    /**
     * The values that the renderer writes in place of `:name` in the description, by name, as `:newest`
     * in "Newest :newest". A `:name` that no value has stays as it is.
     */
    descriptionValues?: {
        [k: string]: FormattedValue;
    };
    /**
     * The icon beside the label.
     */
    icon?: Icon;
    /**
     * What the stat counts.
     */
    label: string;
    /**
     * How the renderer formats a number, such as an amount of money in a currency.
     */
    numeric?: NumberFormat;
    /**
     * The target that the value fills a bar toward.
     */
    progress?: StatProgress;
    /**
     * The range that the value and its comparison cover, one of `ranges`: the one that the viewer
     * picked, which the query string carries as `{widget}[range]=value`, or the stat's default. The
     * stats of one overview that offer ranges share the widget's key.
     */
    range?: StatRange;
    /**
     * The ranges that the viewer picks from to reload the widget, in order.
     *
     * @minItems 1
     */
    ranges?: [StatRange, ...StatRange[]];
    /**
     * The page that the stat leads to, such as the list of the records it counts.
     */
    url?: string;
    /**
     * A number, or under `numeric` the text of an exact one, as a sum of a decimal column arrives,
     * which the renderer formats in the page's locale; under `valueFormat` the timestamp or the count
     * that it writes; any other text shows as it is.
     */
    value: number | string | null;
    /**
     * How the renderer writes `value`, a moment, a size or a length of time. A stat has it or
     * `numeric`, never both.
     */
    valueFormat?: ValueFormat;
}
/**
 * How a stat's value, an aggregate over the last `days`, compares with the same aggregate over the
 * `days` before them, which the renderer words as "+12% vs the previous 30 days". Under a stat's `range`
 * of `mtd`, `qtd` or `ytd`, the value covers the month, the quarter or the year so far, and the period
 * before it the same stretch of the one before, which the renderer words as "+12% vs the same period last
 * month".
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "StatComparison".
 */
export interface StatComparison {
    /**
     * The change as a fraction of the previous value, as `0.12` for 12% more, or none when the
     * previous value was zero or none.
     */
    change: number | null;
    /**
     * How many days each of the two periods spans, or under a `range` of `mtd`, `qtd` or `ytd`, the
     * days of the month, the quarter or the year so far, today's included.
     */
    days: number;
}
/**
 * The target of a stat's value, which a bar under the value fills toward, as a `ProgressColumn`'s does.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "StatProgress".
 */
export interface StatProgress {
    /**
     * The target, a number or the text of an exact one, which the renderer formats as the value. Without
     * one above zero, the stat shows no bar.
     */
    maxValue?: number | string;
    /**
     * The colors of the bar from a share of its maximum up, where the highest that the value reaches
     * wins.
     */
    thresholds?: ProgressThreshold[];
}
/**
 * The data of a `StatsOverviewWidget`.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "StatsOverview".
 */
export interface StatsOverview {
    /**
     * What shows in their place when there are none.
     */
    emptyState?: WidgetEmptyState;
    /**
     * The drawings of the stats' icons.
     */
    iconNodes?: IconNodes;
    /**
     * The stats, in order.
     */
    stats: Stat[];
}
/**
 * The data of a `TableWidget`, and of a `CalendarWidget`, whose `query` lays the records out on the
 * table's calendar: its resource's schema and a page of its records, as a relation
 * manager's tab receives them, with the record actions that the widget offers, whether the table
 * has a pager, and its columns' summaries.
 *
 * This interface was referenced by `HalogenContractV1Schema`'s JSON-Schema
 * via the `definition` "TableWidgetData".
 */
export interface TableWidgetData {
    /**
     * What the user may do to each record of the page.
     */
    can: RecordAbilities;
    /**
     * The resource's list, without a query, which **Open the list** leads to with the table's own.
     * Absent when the list can't show the same records: for a nested resource, for a widget that
     * narrows its query, and for a table apart from a resource.
     */
    listUrl?: string;
    /**
     * Whether the table pages its records, rather than showing the first of them alone.
     */
    paginated: boolean;
    /**
     * The table's search, sort, filters, tab and page.
     */
    query: TableQuery;
    /**
     * What each record action is on each record of the page, when the widget offers them.
     */
    recordActions: RecordActionStates;
    /**
     * The drawings of the icons that the records' cells and record actions name, from the closures of
     * the columns and the actions.
     */
    recordIconNodes?: IconNodes;
    /**
     * Where the rows lead that don't lead to `{resource}/{key}/edit`, or to the View page: where the table's
     * `record_url` says, to the list that opens a simple resource's modal, or nowhere for a nested resource's.
     */
    recordUrls?: RecordUrls;
    /**
     * The page of records that the widget's query asks for.
     */
    records: Records;
    /**
     * The resource, as the user may see it, with the columns that the widget shows.
     */
    resource: Resource;
    /**
     * The summaries of the columns that summarize their values, when any of those that the widget
     * shows does: over the records that the widget's query, search, filters and tab keep, and over
     * the page's when they take several pages.
     */
    summaries?: TableSummaries;
}
/**
 * What a figure computes over the records that its query matches.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenAggregate".
 */
export type ScreenAggregate = 'count' | 'sum' | 'avg' | 'min' | 'max';
/**
 * The drawing of a chart.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenChartType".
 */
export type ScreenChartType = 'line' | 'bar' | 'area' | 'pie';
/**
 * The span of a bucket of time.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenInterval".
 */
export type ScreenInterval = 'day' | 'week' | 'month' | 'year';
/**
 * A part of a screen, told apart by its `type`.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenPart".
 */
export type ScreenPart = ScreenTable | ScreenStats | ScreenChart | ScreenRecord | ScreenWidget | ScreenText;
/**
 * The data of a part, under the part's own query string, told apart by its `type`.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenPartData".
 */
export type ScreenPartData = ScreenTableData | ScreenStatsData | ScreenChartData | ScreenRecordData | ScreenWidgetData;
/**
 * The kind of a part as its viewer sees it.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenPartKind".
 */
export type ScreenPartKind = 'table' | 'stats' | 'chart' | 'record' | 'widget' | 'text' | 'notice';
/**
 * How much of a screen's width a part takes, where the screen is wide enough.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenPartWidth".
 */
export type ScreenPartWidth = 'full' | 'half' | 'third';

/**
 * The screens that the assistant composes and a user may save: the queries that a screen keeps, what a viewer sees of it, and each part's data.
 */
export interface HalogenContractV1Screens {
    [k: string]: unknown;
}
/**
 * A screen in an AI client: what the `show-screen` tool of a panel's MCP server answers under `_meta["halogenhq.dev/screen"]`, for the card that the client draws. It holds only what its reader may see, though a client keeps it from the model.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "McpScreen".
 */
export interface McpScreen {
    /**
     * The data of each part, by the part's `dataUrl`, so that the card asks the server for nothing.
     */
    data: {
        [k: string]: ScreenPartData;
    };
    /**
     * The panel that it comes from.
     */
    panel: McpScreenPanel;
    /**
     * When it was read, in RFC 3339.
     */
    readAt: string;
    /**
     * The screen. Its `url` is the page of the panel that shows the same.
     */
    screen: ScreenView;
    /**
     * The build of the document that draws it, which the document's `ui://` address names. A card of another build shows only the way to the panel.
     */
    v: string;
}
/**
 * A table's page of records.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenTableData".
 */
export interface ScreenTableData {
    /**
     * The table, as a table widget's.
     */
    table: TableWidgetData;
    type: 'table';
}
/**
 * The figures.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenStatsData".
 */
export interface ScreenStatsData {
    /**
     * The figures, as a stats widget's.
     */
    stats: StatsOverview;
    type: 'stats';
}
/**
 * The chart's values.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenChartData".
 */
export interface ScreenChartData {
    /**
     * The chart, as a chart widget's.
     */
    chart: Chart;
    type: 'chart';
}
/**
 * The record.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenRecordData".
 */
export interface ScreenRecordData {
    /**
     * The record, as its View page shows it in a modal.
     */
    record: RecordView;
    type: 'record';
}
/**
 * A host's widget's data.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenWidgetData".
 */
export interface ScreenWidgetData {
    /**
     * The data, which its component reads.
     */
    data: unknown;
    type: 'widget';
}
/**
 * What a card reads of the panel: its address, and how it writes words, numbers and dates for the user.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "McpScreenPanel".
 */
export interface McpScreenPanel {
    /**
     * The panel's name.
     */
    brandName: string;
    /**
     * The locale that numbers and dates are written in, as a BCP 47 tag.
     */
    formattingLocale: string;
    /**
     * The language of its words, as a BCP 47 tag.
     */
    locale: string;
    /**
     * The IANA time zone that dates and times are written in.
     */
    timezone: string;
    /**
     * The panel's address, with its origin.
     */
    url: string;
}
/**
 * A screen as a viewer sees it, resolved for them. The data of each part loads apart from it.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenView".
 */
export interface ScreenView {
    /**
     * The line under the title.
     */
    description?: string;
    /**
     * Its parts, in order.
     */
    parts: ScreenPartView[];
    /**
     * Its title.
     */
    title: string;
    /**
     * The screen as a page.
     */
    url?: string;
}
/**
 * A part of a screen as a viewer sees it.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenPartView".
 */
export interface ScreenPartView {
    /**
     * The component that draws a host's widget.
     */
    component?: string;
    /**
     * Where its data answers, a `ScreenPartData`. Text and a notice have none.
     */
    dataUrl?: string;
    /**
     * The heading over it.
     */
    heading?: string;
    /**
     * The resource's list with the table's query, which **Open the list** leads to.
     */
    listUrl?: string;
    /**
     * The Markdown of a text, or a notice's words.
     */
    text?: string;
    /**
     * What it shows.
     */
    type: ScreenPartKind;
    /**
     * How much of the screen's width it takes, all of it unless set.
     */
    width?: ScreenPartWidth;
}
/**
 * A screen that a user keeps.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "SavedScreen".
 */
export interface SavedScreen {
    /**
     * The line under the title.
     */
    description?: string;
    /**
     * Its ID, a ULID.
     */
    id: string;
    /**
     * Whether the viewer saved it, and so may change it.
     */
    isOwn?: boolean;
    /**
     * Who saved it. Absent on the viewer's own, and once their account is gone.
     */
    owner?: DiscussionUser;
    /**
     * Whether the sidebar lists it.
     */
    pinned?: boolean;
    /**
     * Whether the team sees it.
     */
    shared?: boolean;
    /**
     * Its title.
     */
    title: string;
    /**
     * When it last changed, in RFC 3339.
     */
    updatedAt: string;
    /**
     * Its page.
     */
    url: string;
}
/**
 * The JSON body that saves a screen, `POST {panel}/screens`, or changes one of the user's, `PATCH {panel}/screens/{id}`, which keeps what it leaves out. A new one names a call's screen in `source` or a saved screen in `copy`, never both.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "SavedScreenWrite".
 */
export interface SavedScreenWrite {
    /**
     * A saved screen that the viewer may open, whose queries a new one keeps, private to the viewer. Only `POST` takes it.
     */
    copy?: string;
    /**
     * Whether the sidebar lists it.
     */
    pinned?: boolean;
    /**
     * Whether the team sees it.
     */
    shared?: boolean;
    /**
     * The call whose screen to keep. A change replaces its own with it.
     */
    source?: ScreenSource;
    /**
     * Its title, the screen's own unless set.
     */
    title?: string;
}
/**
 * The call whose screen a save keeps. The browser never sends a screen of its own.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenSource".
 */
export interface ScreenSource {
    /**
     * The conversation's ID.
     */
    conversationId: string;
    /**
     * The call's ID.
     */
    toolCallId: string;
}
/**
 * A screen as the assistant composes it, which is also what a saved one keeps: queries and no data (D50).
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "Screen".
 */
export interface Screen {
    /**
     * A line under the title.
     */
    description?: string;
    /**
     * What it shows, in order.
     *
     * @minItems 1
     * @maxItems 12
     */
    parts:
        | [ScreenPart]
        | [ScreenPart, ScreenPart]
        | [ScreenPart, ScreenPart, ScreenPart]
        | [ScreenPart, ScreenPart, ScreenPart, ScreenPart]
        | [ScreenPart, ScreenPart, ScreenPart, ScreenPart, ScreenPart]
        | [ScreenPart, ScreenPart, ScreenPart, ScreenPart, ScreenPart, ScreenPart]
        | [ScreenPart, ScreenPart, ScreenPart, ScreenPart, ScreenPart, ScreenPart, ScreenPart]
        | [ScreenPart, ScreenPart, ScreenPart, ScreenPart, ScreenPart, ScreenPart, ScreenPart, ScreenPart]
        | [ScreenPart, ScreenPart, ScreenPart, ScreenPart, ScreenPart, ScreenPart, ScreenPart, ScreenPart, ScreenPart]
        | [
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart
          ]
        | [
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart
          ]
        | [
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart,
              ScreenPart
          ];
    /**
     * Its title.
     */
    title: string;
}
/**
 * A table of a resource's records.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenTable".
 */
export interface ScreenTable {
    /**
     * The columns that it shows, the list's own unless set.
     *
     * @minItems 1
     */
    columns?: [string, ...string[]];
    /**
     * Values by filter name.
     */
    filters?: {};
    /**
     * A group of the list, after a `-` for a descending order.
     */
    group?: string;
    /**
     * The heading over it.
     */
    heading?: string;
    /**
     * One of the resource's lenses, by name, whose list takes the place of the resource's. Never with `tab`.
     */
    lens?: string;
    /**
     * The key of the parent's record, for a nested resource.
     */
    parent?: RecordKey;
    /**
     * How many records a page has.
     */
    per_page?: number;
    /**
     * The resource's slug.
     */
    resource: string;
    /**
     * Words that each record matches.
     */
    search?: string;
    /**
     * Columns apart by commas, each after a `-` for a descending order.
     */
    sort?: string;
    /**
     * One of the list's tabs, by name. Never with `lens`.
     */
    tab?: string;
    type: 'table';
    /**
     * How much of the screen's width it takes, all of it unless set.
     */
    width?: ScreenPartWidth;
}
/**
 * A row of figures, side by side.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenStats".
 */
export interface ScreenStats {
    /**
     * The heading over it.
     */
    heading?: string;
    /**
     * The figures.
     *
     * @minItems 1
     * @maxItems 6
     */
    stats:
        | [ScreenStat]
        | [ScreenStat, ScreenStat]
        | [ScreenStat, ScreenStat, ScreenStat]
        | [ScreenStat, ScreenStat, ScreenStat, ScreenStat]
        | [ScreenStat, ScreenStat, ScreenStat, ScreenStat, ScreenStat]
        | [ScreenStat, ScreenStat, ScreenStat, ScreenStat, ScreenStat, ScreenStat];
    type: 'stats';
    /**
     * How much of the screen's width it takes, all of it unless set.
     */
    width?: ScreenPartWidth;
}
/**
 * A figure over a resource's records.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenStat".
 */
export interface ScreenStat {
    /**
     * What it computes.
     */
    aggregate: ScreenAggregate;
    /**
     * The column that it computes over, for any aggregate but `count`.
     */
    column?: string;
    /**
     * A date column.
     */
    date?: string;
    /**
     * How many days of `date` it covers, beside the same number before them.
     */
    days?: number;
    /**
     * Values by filter name.
     */
    filters?: {};
    /**
     * What it counts.
     */
    label: string;
    /**
     * One of the resource's lenses, by name, whose list takes the place of the resource's. Never with `tab`.
     */
    lens?: string;
    /**
     * The key of the parent's record, for a nested resource.
     */
    parent?: RecordKey;
    /**
     * The resource's slug.
     */
    resource: string;
    /**
     * Words that each record matches.
     */
    search?: string;
    /**
     * One of the list's tabs, by name. Never with `lens`.
     */
    tab?: string;
}
/**
 * A chart of a resource's records, over time or by a column.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenChart".
 */
export interface ScreenChart {
    /**
     * What it computes.
     */
    aggregate: ScreenAggregate;
    /**
     * The column that it groups by, in place of `date`.
     */
    by?: string;
    /**
     * How it draws.
     */
    chart: ScreenChartType;
    /**
     * The column that it computes over, for any aggregate but `count`.
     */
    column?: string;
    /**
     * A date column.
     */
    date?: string;
    /**
     * Values by filter name.
     */
    filters?: {};
    /**
     * The heading over it.
     */
    heading?: string;
    /**
     * The span of each bucket of `date`.
     */
    interval?: ScreenInterval;
    /**
     * How many buckets it covers, up to today's.
     */
    last?: number;
    /**
     * One of the resource's lenses, by name, whose list takes the place of the resource's. Never with `tab`.
     */
    lens?: string;
    /**
     * The key of the parent's record, for a nested resource.
     */
    parent?: RecordKey;
    /**
     * The resource's slug.
     */
    resource: string;
    /**
     * Words that each record matches.
     */
    search?: string;
    /**
     * One of the list's tabs, by name. Never with `lens`.
     */
    tab?: string;
    type: 'chart';
    /**
     * How much of the screen's width it takes, all of it unless set.
     */
    width?: ScreenPartWidth;
}
/**
 * A record's view.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenRecord".
 */
export interface ScreenRecord {
    /**
     * The heading over it.
     */
    heading?: string;
    /**
     * The record's route key.
     */
    key: RecordKey;
    /**
     * The key of the parent's record, for a nested resource.
     */
    parent?: RecordKey;
    /**
     * The resource's slug.
     */
    resource: string;
    type: 'record';
    /**
     * How much of the screen's width it takes, all of it unless set.
     */
    width?: ScreenPartWidth;
}
/**
 * A widget that the host offers to the assistant.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenWidget".
 */
export interface ScreenWidget {
    /**
     * The values of its filters, by name.
     */
    filters?: {};
    /**
     * The heading over it.
     */
    heading?: string;
    type: 'widget';
    /**
     * The widget's name.
     */
    widget: string;
    /**
     * How much of the screen's width it takes, all of it unless set.
     */
    width?: ScreenPartWidth;
}
/**
 * A text between the other parts, as Markdown.
 *
 * This interface was referenced by `HalogenContractV1Screens`'s JSON-Schema
 * via the `definition` "ScreenText".
 */
export interface ScreenText {
    /**
     * The text.
     */
    text: string;
    type: 'text';
    /**
     * How much of the screen's width it takes, all of it unless set.
     */
    width?: ScreenPartWidth;
}
/**
 * Where the bell that opens the users' notifications sits: in the header, or in the sidebar.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "DatabaseNotificationsPosition".
 */
export type DatabaseNotificationsPosition = 'topbar' | 'sidebar';
/**
 * How much room the panel's controls, rows and sections take, as one set of the design system's
 * tokens. Whatever the density, a control on a touch screen keeps a hit area of at least 44px.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "Density".
 */
export type Density = 'comfortable' | 'compact';
/**
 * Where the toasts show: on the top or the bottom edge of the page, at its start, its center or its
 * end, which follow the writing direction.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "NotificationsPosition".
 */
export type NotificationsPosition =
    'top-start' | 'top-center' | 'top-end' | 'bottom-start' | 'bottom-center' | 'bottom-end';
/**
 * A place in the panel's layout where a component of an asset module renders, as Filament's
 * `PanelsRenderHook` names them.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "RenderHook".
 */
export type RenderHook =
    | 'headEnd'
    | 'bodyEnd'
    | 'loginFormBefore'
    | 'loginFormAfter'
    | 'requestPasswordResetFormBefore'
    | 'requestPasswordResetFormAfter'
    | 'resetPasswordFormBefore'
    | 'resetPasswordFormAfter'
    | 'sidebarNavStart'
    | 'sidebarNavEnd'
    | 'userMenuBefore'
    | 'userMenuAfter'
    | 'topbarStart'
    | 'topbarEnd'
    | 'tenantMenuBefore'
    | 'tenantMenuAfter'
    | 'globalSearchBefore'
    | 'globalSearchAfter'
    | 'contentBefore'
    | 'contentAfter'
    | 'pageHeaderHeadingBefore'
    | 'pageHeaderHeadingAfter'
    | 'pageHeaderActionsBefore'
    | 'pageHeaderActionsAfter'
    | 'pageHeaderWidgetsBefore'
    | 'pageHeaderWidgetsAfter'
    | 'pageFooterWidgetsBefore'
    | 'pageFooterWidgetsAfter'
    | 'subNavigationBefore'
    | 'subNavigationAfter'
    | 'listRecordsTabsStart'
    | 'listRecordsTabsEnd'
    | 'listRecordsTableBefore'
    | 'listRecordsTableAfter'
    | 'relationManagerBefore'
    | 'relationManagerAfter'
    | 'tableToolbarStart'
    | 'tableToolbarEnd'
    | 'tableEmptyStateEnd'
    | 'tableRecordActionsBefore'
    | 'tableRecordActionsAfter'
    | 'formStart'
    | 'formEnd'
    | 'actionModalContentBefore'
    | 'actionModalContentAfter'
    | 'tableWidgetStart'
    | 'tableWidgetEnd'
    | 'userMenuItemsBefore'
    | 'userMenuItemsAfter'
    | 'tenantMenuItemsBefore'
    | 'tenantMenuItemsAfter';
/**
 * One of Tailwind's breakpoints, a width of the window: the shell alone lays out by it, while what
 * the pages hold follows the width of its own container (see `ContainerSize`).
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "ScreenSize".
 */
export type ScreenSize = 'sm' | 'md' | 'lg' | 'xl';
/**
 * How the sidebar collapses on a wide screen. On a narrow one, below its breakpoint, it opens over
 * the page.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "SidebarCollapsible".
 */
export type SidebarCollapsible = 'icon' | 'offcanvas' | 'none';
/**
 * Where a sub-navigation shows beside its pages: a record's View and Edit pages, its relation pages
 * and its custom pages, and the pages of a cluster's members.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "SubNavigationPosition".
 */
export type SubNavigationPosition = 'start' | 'end' | 'top';
/**
 * Where the user menu shows.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "UserMenuPosition".
 */
export type UserMenuPosition = 'sidebar' | 'topbar';

/**
 * The props that every page of the panel shares: the panel, its navigation, the user and the rest. Each is an Inertia prop of its mode, and a prop that a visit leaves out is absent: `pageHookProps` comes with each page that has such a hook, `renderHookProps`, `tenants` and `databaseNotifications` load when a reload asks for them, and `queuedRuns` and `unreadDatabaseNotificationsCount` load after the page, live on the user's channel when the panel broadcasts.
 */
export interface HalogenContractV1Shared {
    [k: string]: unknown;
}
/**
 * An ES module that registers the host's or a plugin's components and pages. One that lists none of them loads
 * with every page of the panel's layout; one that lists them loads with a page that shows one of them, before the page
 * renders.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "AssetModule".
 */
export interface AssetModule {
    /**
     * The components that it registers, which a page shows as a custom component or in a render hook.
     */
    components?: string[];
    /**
     * The custom pages that it registers.
     */
    pages?: string[];
    /**
     * The URLs of the stylesheets that load with it, before what it registers renders.
     */
    stylesheets?: string[];
    /**
     * Its URL, at its content hash.
     */
    url: string;
}
/**
 * The logged-in user, as every page shares them.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "Auth".
 */
export interface Auth {
    /**
     * The impersonation that the user is in, when another user acts as them.
     */
    impersonation?: Impersonation;
    /**
     * The user, or none for a guest.
     */
    user: PanelUser | null;
}
/**
 * Another user's acting as the logged-in user, which every page's banner shows with a way to stop.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "Impersonation".
 */
export interface Impersonation {
    /**
     * Where "Return to your account" sends its `DELETE`.
     */
    stopUrl: string;
}
/**
 * The signed-in user that every page shares as `auth.user`. It carries only what the panel shows,
 * never the whole model, since page props live on in the browser's history.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "PanelUser".
 */
export interface PanelUser {
    /**
     * The URL of the user's avatar, when they have one.
     */
    avatarUrl: string | null;
    /**
     * The user's email address, when they have one.
     */
    email: string | null;
    /**
     * The ID that the session stores.
     */
    id: RecordKey;
    /**
     * The user's name.
     */
    name: string;
}
/**
 * How the browser of a panel that broadcasts connects to its Reverb server, which speaks the Pusher
 * protocol: the application's key, never its secret, the server's host and port, and the panel's
 * route that authorizes the private channels.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "Broadcasting".
 */
export interface Broadcasting {
    /**
     * The URL that authorizes a subscription to a private channel of the page shown, the panel's
     * `{panel}/broadcasting/auth`, or under a tenant the tenant's `{panel}/{tenant}/broadcasting/auth`.
     */
    authEndpoint: string;
    /**
     * Whether the connection is encrypted, `wss`.
     */
    forceTls: boolean;
    /**
     * The application's key, `REVERB_APP_KEY`.
     */
    key: string;
    /**
     * The server's host, such as `localhost`.
     */
    wsHost: string;
    /**
     * The server's port, such as `8080`.
     */
    wsPort: number;
}
/**
 * A resource whose records the user may create, which the command palette offers Create for on
 * every page.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "CreatableResource".
 */
export interface CreatableResource {
    /**
     * The name of one of its records, such as `post`.
     */
    modelLabel: string;
    /**
     * Where the user creates one: the resource's create page, or a simple resource's list with its
     * create modal open.
     */
    url: string;
}
/**
 * A notification that a user keeps in their notifications until they remove it.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "DatabaseNotification".
 */
export interface DatabaseNotification {
    /**
     * When it was sent, as an RFC 3339 timestamp.
     */
    createdAt: string;
    /**
     * The notification's key.
     */
    id: string;
    /**
     * What the notification says.
     */
    notification: Notification;
    /**
     * When the user read it, as an RFC 3339 timestamp, or none while it is unread.
     */
    readAt?: string;
}
/**
 * A page of the user's notifications, an infinite scroll prop whose cursors travel apart from it.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "DatabaseNotificationPage".
 */
export interface DatabaseNotificationPage {
    /**
     * The page's notifications, newest first.
     */
    data: DatabaseNotification[];
    /**
     * The drawings of the icons that the page's notifications name.
     */
    iconNodes?: IconNodes;
}
/**
 * How the panel shows the users' notifications.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "DatabaseNotifications".
 */
export interface DatabaseNotifications {
    /**
     * How often the bell reloads the unread count, in milliseconds, or never without one.
     */
    pollingInterval?: number;
    /**
     * Where the bell sits, in the header unless set.
     */
    position?: DatabaseNotificationsPosition;
}
/**
 * The mark of the environment that the application runs in, which tells its pages from another's.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "EnvironmentIndicator".
 */
export interface EnvironmentIndicator {
    /**
     * The color of the badge and of the line along the top of the window.
     */
    color: Color;
    /**
     * The environment's name, such as `Staging`.
     */
    label: string;
}
/**
 * The wording of the toast of a failed request.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "ErrorNotification".
 */
export interface ErrorNotification {
    /**
     * The text under the heading.
     */
    body?: string;
    /**
     * The toast's heading.
     */
    title: string;
}
/**
 * How the command palette searches the panel's records.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "GlobalSearch".
 */
export interface GlobalSearch {
    /**
     * How long the palette waits for the user to stop typing before it searches, in milliseconds.
     */
    debounce: number;
    /**
     * The keyboard shortcuts that open the palette, in one string, each apart by a space, as UI SDK
     * takes them: `mod+k`. The top bar's search field shows the first.
     */
    keyBindings: string;
}
/**
 * An item of the user menu: a link, such as to the user's profile, or an action that runs for the
 * user, such as clearing their drafts, which posts to `{panel}/user-menu/actions/{name}`.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "MenuItem".
 */
export interface MenuItem {
    /**
     * The action that the item runs, for an action, with its modal.
     */
    action?: Action;
    /**
     * The item's color, such as `danger` for one that deletes.
     */
    color?: Color;
    /**
     * The icon before the item's text.
     */
    icon?: Icon;
    /**
     * The item's text.
     */
    label: string;
    /**
     * Whether the link opens in a new tab.
     */
    openUrlInNewTab?: boolean;
    /**
     * Where the link leads, for a link.
     */
    url?: string;
}
/**
 * A group of the panel's sidebar. The items without a group form one group without a label.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "NavigationGroup".
 */
export interface NavigationGroup {
    /**
     * Whether the group starts collapsed, until the user opens it.
     */
    collapsed?: boolean;
    /**
     * Whether the user can collapse the group.
     */
    collapsible?: boolean;
    /**
     * The icon that stands for the group in a sidebar collapsed to its icons, as the one menu of its items.
     */
    icon?: Icon;
    /**
     * The drawings of the group's icon and of its items'.
     */
    iconNodes?: IconNodes;
    /**
     * The links in the group, in order.
     */
    items: NavigationItem[];
    /**
     * The group's heading, or none for the items without a group.
     */
    label?: string;
}
/**
 * A link of the panel's sidebar, such as a resource's list.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "NavigationItem".
 */
export interface NavigationItem {
    /**
     * The icon in place of `icon` while the item is active.
     */
    activeIcon?: Icon;
    /**
     * The item is active on the pages whose path matches this pattern, in which `*` matches any run of
     * characters, and one that ends the pattern after a segment's name keeps to that segment: `/admin/posts*`
     * covers the list and every page under it, never `/admin/posts-archive`. A pattern with a query string,
     * such as `/admin/posts?tab=draft`, matches the page's path and query string.
     */
    activePattern: string;
    /**
     * The items under this one, in order, which the navigation nests below it. A child has none.
     */
    children?: NavigationItem[];
    /**
     * The icon before the link's text.
     */
    icon?: Icon;
    /**
     * Whether the link is a cluster's, which opens the first of its members that the user may open.
     */
    isCluster?: boolean;
    /**
     * The link's text.
     */
    label: string;
    /**
     * Refreshes the badge as records change.
     */
    live?: Live;
    /**
     * Whether the link opens in a new tab.
     */
    openUrlInNewTab?: boolean;
    /**
     * The item's place in its group, lowest first. Items without one follow, in the panel's order.
     */
    sort?: number;
    /**
     * Where the link leads.
     */
    url: string;
}
/**
 * The panel shared with every page.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "Panel".
 */
export interface Panel {
    /**
     * The host's and the plugins' ES modules, which the renderer loads with the pages that need them.
     */
    assetModules?: AssetModule[];
    /**
     * The panel's assistant, for a user who may open it while a provider serves it.
     */
    assistant?: AssistantPanel;
    /**
     * The logo shown instead of the brand name, whose text alternative is the brand name.
     */
    brandLogo?: string;
    /**
     * The logo that the sidebar shows collapsed to its icons, such as a square mark.
     */
    brandLogoCollapsed?: string;
    /**
     * The logo's height, a CSS length such as `2rem`.
     */
    brandLogoHeight?: string;
    /**
     * The panel's name, which the sidebar and the page titles show.
     */
    brandName: string;
    /**
     * How the browser connects to the panel's broadcasts, when the panel broadcasts its writes over
     * Reverb: the lists then refresh as their records change, and the user's notifications reach
     * each panel they have open.
     */
    broadcasting?: Broadcasting;
    /**
     * The URL of the ES module whose default export is the `Catalog` of the page's `locale`, such as
     * `/admin/lang/vi.js?id=3f2a9c41d07be586`: Halogen's `en` messages under the host's translations.
     * The renderer loads it before it renders the page. The URL changes with the messages, and the
     * module never does.
     */
    catalogUrl: string;
    /**
     * The resources whose records the user may create, in the panel's order, which the command
     * palette offers Create for. The browser keeps them from page to page as it keeps the sidebar.
     */
    creatableResources?: CreatableResource[];
    /**
     * The logo shown in dark mode instead of `brandLogo`.
     */
    darkModeBrandLogo?: string;
    /**
     * The users' notifications, when the panel keeps them: the bell in the header shows the prop
     * `unreadDatabaseNotificationsCount` and opens the drawer, which asks for the optional infinite
     * scroll prop `databaseNotifications`.
     */
    databaseNotifications?: DatabaseNotifications;
    /**
     * How much room the controls, rows and sections take: `comfortable` unless the panel sets
     * `compact`.
     */
    density: Density;
    /**
     * The environment that the application runs in, when the panel marks it: the renderer draws its label
     * as a badge and its color along the top of the window, on every page.
     */
    environment?: EnvironmentIndicator;
    /**
     * The panel's own wording of the toast of a request that failed outside a page, by status, such
     * as a save that the server refused with a `413` before the panel saw it. The renderer words the
     * statuses this leaves out.
     */
    errorNotifications?: {
        [k: string]: ErrorNotification;
    };
    /**
     * The BCP 47 tag of the locale that the page writes its numbers, amounts of money and dates in,
     * and its number inputs read typed numbers in, such as `vi` or `en-GB`: the page's `locale`
     * unless the panel sets another, whatever the browser's.
     */
    formattingLocale: string;
    /**
     * The global search, when the panel searches its resources' records: the command palette then
     * searches them as the user types, from the top bar's search field or a key binding.
     */
    globalSearch?: GlobalSearch;
    /**
     * Whether an item has a badge, which the page then asks for as the optional prop
     * `navigationBadges`.
     */
    hasNavigationBadges?: boolean;
    /**
     * Whether the panel keeps views of its lists, which the command palette then asks
     * `GET {panel}/saved-views` for as it opens. Absent for a guest.
     */
    hasSavedViews?: boolean;
    /**
     * What the sidebar, the command palette and a link back to the home dashboard call it, when it has a
     * `title` or a `navigation_label` of its own. Absent for a guest, and for a dashboard named by the catalog's
     * `pages.dashboard.title`.
     */
    homeLabel?: string;
    /**
     * Where the logo leads, and the panel's own path then sends the user, when it isn't the panel's
     * path: a panel without a home dashboard has no Dashboard item then. `null`, in a panel that sets one, when the user has none.
     */
    homeUrl?: string | null;
    /**
     * The drawings of the icons in `icons`.
     */
    iconNodes?: IconNodes;
    /**
     * The icons that replace the panel's own, by the place they show in.
     */
    icons?: {
        [k: string]: Icon;
    };
    /**
     * After how many seconds without an activity the panel logs a member out. The renderer warns them a minute
     * before. Absent on a panel without a limit.
     */
    idleTimeout?: number;
    /**
     * The BCP 47 tag of the locale whose messages the page shows, such as `en` or `pt-BR`.
     */
    locale: string;
    /**
     * The BCP 47 tags of the locales that the user menu's language switcher offers, in the panel's
     * order, each named in its own language. A panel with one locale offers none.
     */
    locales?: string[];
    /**
     * The user attribute that the login form asks for, such as `email`.
     */
    loginField: string;
    /**
     * The seconds until the panel ends the member's login, whatever they do. The renderer warns them a minute
     * before. Absent on a panel without such a limit.
     */
    loginSecondsLeft?: number;
    /**
     * Where a guest logs in, which the error page links to. Only a guest receives it.
     */
    loginUrl?: string;
    /**
     * How wide the pages' content is at most, unless a resource or a page sets its own, or the
     * renderer's width, `7xl`.
     */
    maxContentWidth?: Width;
    /**
     * The sidebar: the links to the resources the current user can view, in groups. The browser
     * keeps it from page to page, so a visit from a page that has it leaves it out. A visit from a page of the panel, which keeps it, leaves it out.
     */
    navigation?: NavigationGroup[];
    /**
     * Where the toasts show, the bottom end of the page unless set.
     */
    notificationsPosition?: NotificationsPosition;
    /**
     * Where a member confirms it's them, which the dialog over an action that requires it asks. The
     * panel's own URL, since `path` may be the current tenant's. Left out on a page of a host that doesn't
     * answer it, whose runs lead to the confirm page.
     */
    passwordConfirmationUrl?: string;
    /**
     * The URL path that the page's panel routes answer under, which the renderer builds the URLs of
     * the resources, the uploads and the user's menu on: the panel's, such as `/admin`, or in a panel
     * with tenants, the current tenant's, such as `/admin/forge`.
     */
    path: string;
    /**
     * The components of the asset modules that render in the layout's `RenderHook`s, in order.
     */
    renderHooks?: RenderHookComponent[];
    /**
     * Whether the renderer tells the server that the member is active, with `POST {path}/idle` at most once a
     * minute: a panel of the application has an `idleTimeout`, this one or another that the same login opens.
     */
    reportsActivity?: boolean;
    /**
     * How the sidebar collapses, and whether it is collapsed.
     */
    sidebar: Sidebar;
    /**
     * How wide the login pages' content is at most, or the renderer's width, `sm`.
     */
    simplePageMaxContentWidth?: Width;
    /**
     * Where a record's or a cluster's sub-navigation shows, at the start of the page's content unless
     * set.
     */
    subNavigationPosition?: SubNavigationPosition;
    /**
     * The tenant whose records the page shows, in a panel with tenants, which keys what the browser
     * keeps per user and heads the sidebar's tenant menu. `null`, in a panel with tenants, on a page that shows a guest or a user of none.
     */
    tenant?: PanelTenant | null;
    /**
     * The IANA name of the time zone that the page shows dates in and its pickers read them in,
     * such as `Asia/Ho_Chi_Minh`, whatever the browser's.
     */
    timezone: string;
    /**
     * Whether the navigation shows in the topbar, each group as a menu of its items, rather than in
     * the sidebar, which then opens over the page only below its breakpoint.
     */
    topNavigation?: boolean;
    /**
     * The user menu of a logged-in member, or none when the panel has none.
     */
    userMenu?: UserMenu;
    /**
     * Whether the pages leave out their breadcrumbs.
     */
    withoutBreadcrumbs?: boolean;
    /**
     * Whether a request that failed outside a page shows Inertia's error dialog rather than a toast.
     */
    withoutErrorNotifications?: boolean;
    /**
     * Whether the panel shows no navigation, in neither the sidebar nor the topbar, so that its pages
     * take the whole width under the topbar.
     */
    withoutNavigation?: boolean;
    /**
     * Whether the password inputs of the panel's own forms leave out the button that shows what the
     * user typed.
     */
    withoutRevealablePasswords?: boolean;
    /**
     * Whether the user menu leaves out the theme choice, so that every page has the default theme.
     */
    withoutThemeSwitcher?: boolean;
    /**
     * Whether the pages leave out the topbar, whose breadcrumbs then head the page's content.
     */
    withoutTopbar?: boolean;
    /**
     * Whether leaving a form with unsaved changes asks nothing first.
     */
    withoutUnsavedChangesAlerts?: boolean;
}
/**
 * A component that a `RenderHook` renders, by the name its asset module registers it under, and
 * the pages it renders on.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "RenderHookComponent".
 */
export interface RenderHookComponent {
    /**
     * The name that the asset module registers the component under.
     */
    component: string;
    /**
     * Where it renders.
     */
    hook: RenderHook;
    /**
     * The pages it renders on, or every page when empty.
     */
    pages?: PageComponent[];
    /**
     * What the component receives as `props`: `null` for a component whose props each visit
     * computes, which `propsKey` names.
     */
    props: unknown;
    /**
     * The key of the component's props when each visit computes them for the user on the page: in the shared
     * prop `pageHookProps` for a hook above the page's content, which are `contentBefore`,
     * `pageHeaderHeadingBefore`, `pageHeaderHeadingAfter` and `formStart`, and in the optional shared prop
     * `renderHookProps` for any other, which the page asks for once the component shows.
     */
    propsKey?: string;
    /**
     * The slugs of the resources on whose pages it renders, or every page's when empty. On the pages of a nested
     * resource, its slug is its path under the parent record, such as `meetups/12/agenda-items`, as the page's
     * `resource` gives it.
     */
    resources?: string[];
}
/**
 * The panel's sidebar: how it collapses, its widths and breakpoint, and whether it is collapsed for
 * this user.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "Sidebar".
 */
export interface Sidebar {
    /**
     * The breakpoint below which it opens over the page, or the renderer's, `lg`.
     */
    breakpoint?: ScreenSize;
    /**
     * Its width collapsed to its icons, a CSS length, or the renderer's.
     */
    collapsedWidth?: string;
    /**
     * How it collapses, to its icons unless set.
     */
    collapsible?: SidebarCollapsible;
    /**
     * Whether the user keeps it collapsed or open, as the `sidebar_state` cookie holds it across their visits. Without it the user has chosen neither: a sidebar that collapses to its icons starts as them below `xl`, and any other starts open.
     */
    isCollapsed?: boolean;
    /**
     * Its width, a CSS length such as `18rem`, or the renderer's.
     */
    width?: string;
}
/**
 * The current tenant of a panel with tenants, such as the publication whose posts the page lists.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "PanelTenant".
 */
export interface PanelTenant {
    /**
     * The tenant's avatar, or none for its initials.
     */
    avatarUrl?: string;
    /**
     * The line above the name, such as "Current publication".
     */
    label?: string;
    /**
     * The tenant menu, at the top of the sidebar, or none in a panel without one.
     */
    menu?: TenantMenu;
    /**
     * The tenant's name, such as "The Forge".
     */
    name: string;
    /**
     * The tenant's home in the panel, which tells it apart from the user's other tenants.
     */
    url: string;
}
/**
 * The tenant menu: the user's other tenants, which the optional shared prop `tenants` holds once the
 * menu opens, then the host's items and the links to the tenant's profile, its billing and the
 * registration of a new tenant, each when the panel has it.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "TenantMenu".
 */
export interface TenantMenu {
    /**
     * The link to the tenant's billing, in a panel with a billing provider.
     */
    billing?: MenuItem;
    /**
     * The drawings of the items' icons.
     */
    iconNodes?: IconNodes;
    /**
     * The host's items that the user may see: links, and actions that post to
     * `{tenant}/tenant-menu/actions/{name}`.
     */
    items?: MenuItem[];
    /**
     * The link to the tenant's profile page, for a user who may edit the tenant.
     */
    profile?: MenuItem;
    /**
     * The link to the page that registers a new tenant, for a user who may create one.
     */
    registration?: MenuItem;
    /**
     * Whether the menu leaves out the list of the user's tenants, so that it never asks for
     * `tenants`.
     */
    withoutSwitcher?: boolean;
}
/**
 * The user menu of the logged-in user: where it shows, and its items in groups, which its theme
 * choice and logout follow.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "UserMenu".
 */
export interface UserMenu {
    /**
     * The items that the user may see, in groups that dividers part.
     */
    groups?: MenuItem[][];
    /**
     * The drawings of the items' icons.
     */
    iconNodes?: IconNodes;
    /**
     * Where the menu shows, at the end of the bar above the page unless set.
     */
    position?: UserMenuPosition;
}
/**
 * A queued action, an import or an export that the user started, as every page follows it until it ends.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "QueuedRun".
 */
export interface QueuedRun {
    /**
     * The URL that cancels it, with a `DELETE`. Absent once it ended or was cancelled, and for an export.
     */
    cancelUrl?: string;
    /**
     * The run's ID, the same from its start to its end.
     */
    id: string;
    /**
     * Whether the user cancelled it. The job that runs still finishes before the run ends.
     */
    isCancelled: boolean;
    /**
     * Whether the queue has started none of its jobs yet.
     */
    isWaiting: boolean;
    /**
     * The action's label, such as "Unsubscribe", or the transfer's, such as "Import Subscribers".
     */
    label: string;
    /**
     * How it went, as the user's database notification says it. Absent while the run goes on.
     */
    notification?: Notification;
    /**
     * How much of it has run, from 0 to 100. Absent while it waits, and where it has no parts to count, such as an action on no record.
     */
    progress?: number;
    /**
     * How many records or rows it runs on: 0 for an action on no record, whose title is its label alone.
     */
    records: number;
    /**
     * The command that starts a worker for its queue, for the developer: only while the run waits, and only while the
     * application runs in its framework's debug mode. Absent everywhere else.
     */
    workerCommand?: string;
}
/**
 * The props that every page of the panel shares.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "SharedProps".
 */
export interface SharedProps {
    /**
     * The logged-in user.
     */
    auth: Auth;
    /**
     * The user's notifications, newest first, once the drawer asks for them: the pages it has
     * scrolled through.
     */
    databaseNotifications?: DatabaseNotificationPage | null;
    /**
     * The drawings of the icons that the page's own props name, such as a header action's. What loads or is
     * kept apart from the page carries its own: `resource`, the sidebar, the user menu, the records, the
     * widgets and the notifications.
     */
    iconNodes?: IconNodes;
    /**
     * The badges of the sidebar's items, by URL, once they load after the page: only a panel with
     * badges has them.
     */
    navigationBadges?: {
        [k: string]: NavigationBadge;
    } | null;
    /**
     * The props of the render hooks' components above the page's content that each visit computes for the user on the
     * page, with its resource and its record, by their `propsKey`. A component scoped to resources or pages has props on
     * those alone.
     */
    pageHookProps?: {
        [k: string]: unknown;
    };
    /**
     * The panel, with the sidebar and the user menu of a member.
     */
    panel: Panel;
    /**
     * The queued actions, imports and exports that the user started in this panel and tenant and that
     * go on, and those that ended within the last minute.
     */
    queuedRuns?: QueuedRun[] | null;
    /**
     * The props of the other render hooks' components that each visit computes for the user on the
     * page, by their `propsKey`, once a page that shows one of them asks for them. A component scoped to resources has props on those resources' pages alone.
     */
    renderHookProps?: {
        [k: string]: unknown;
    } | null;
    /**
     * The user's other tenants, once the tenant menu asks for them as it opens, so that a visit never
     * reads the user's memberships: only a panel with a tenant switcher has them.
     */
    tenants?: TenantItem[] | null;
    /**
     * How many of the user's notifications are unread, which every page of a panel that keeps them
     * carries: `null` when the store failed to count them, which the server reported, and which
     * hides the bell.
     */
    unreadDatabaseNotificationsCount?: number | null;
}
/**
 * One of the user's tenants in the tenant menu, which leads to the page that the user is on, under that
 * tenant.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "TenantItem".
 */
export interface TenantItem {
    /**
     * The tenant's avatar, or none for its initials.
     */
    avatarUrl?: string;
    /**
     * The tenant's name.
     */
    name: string;
    /**
     * The page that the user is on, under this tenant, or the tenant's home where that page has no
     * counterpart, as for a record of the current tenant.
     */
    url: string;
}
/**
 * An item of a sub-navigation: one of a record's pages that the user may open, such as its View page,
 * its edit page, a page of its own or a page of its related records, or one of a cluster's members
 * that the user may open, a resource's list or a page. A relation page whose manager is hidden for the
 * record has no item, and its URL answers `404`.
 *
 * This interface was referenced by `HalogenContractV1Shared`'s JSON-Schema
 * via the `definition` "SubNavigationItem".
 */
export interface SubNavigationItem {
    /**
     * The icon before the item's text.
     */
    icon?: Icon;
    /**
     * Whether the page is the one that shows.
     */
    isActive?: boolean;
    /**
     * The item's text.
     */
    label: string;
    /**
     * The page's URL. A relation page is at its relation's name in kebab-case under the record,
     * such as `posts/12/post-tags`.
     */
    url: string;
}
/**
 * A file field's value as the form submits it: a stored file's path or an upload's token, a list of them for a field of several files, or `null` for none.
 *
 * This interface was referenced by `HalogenContractV1Uploads`'s JSON-Schema
 * via the `definition` "FileFieldValue".
 */
export type FileFieldValue = string | string[] | null;
/**
 * The query string of `POST {panel}/uploads`, whose multipart form holds the `file` alone: what the upload is for and the field that takes the file, which the server authorizes before it reads the body. A field in a repeater item or a builder block is named by its path, such as `speakers.headshot`.
 *
 * This interface was referenced by `HalogenContractV1Uploads`'s JSON-Schema
 * via the `definition` "UploadRequest".
 */
export type UploadRequest = UploadTarget & {
    /**
     * The field's path.
     */
    field: string;
};
/**
 * What an upload is for, which its token binds to: a resource's form, with `record` on a record's edit page, or the modal of one of its actions, with `record` for an action that runs on one; the form of a relation manager, which is a `resource` by its path, with the related `record` that it edits; or a page's form by its path under the panel, with `action` for the modal of one of a schema page's header actions. A footer action's modal names it after the action that it opens from, as `publish.schedule-post`. Its parts stay open, so that `UploadRequest` closes them with its `field`.
 *
 * This interface was referenced by `HalogenContractV1Uploads`'s JSON-Schema
 * via the `definition` "UploadTarget".
 */
export type UploadTarget =
    | {
          /**
           * The resource's slug, or a relation manager's path under the panel, as `customers/12/relations/documents`.
           */
          resource: string;
          /**
           * The route key of the record that the form edits or the action runs on.
           */
          record?: string;
          /**
           * The action's name, such as `upload-slides`.
           */
          action?: string;
      }
    | {
          /**
           * The page's path under the panel, as `Page.slug` gives it: a schema page's slug, a record page's path on its record, as `posts/12/seo-preview`, or empty for the panel's home dashboard.
           */
          page: string;
          /**
           * The name of the page's header action.
           */
          action?: string;
      };

/**
 * A file field's uploads: the request, its token and the field's value.
 */
export interface HalogenContractV1Uploads {
    [k: string]: unknown;
}
/**
 * What an upload answers: the token that the form submits in the file's place, opaque to the browser. It binds to what the upload is for, to the field's path and to the session.
 *
 * This interface was referenced by `HalogenContractV1Uploads`'s JSON-Schema
 * via the `definition` "UploadToken".
 */
export interface UploadToken {
    token: string;
}
