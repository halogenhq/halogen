# The assistant and the screens

This names React's files. Vue and Svelte have them at the same path, as [the renderers](../SKILL.md#the-renderers) says.

## The assistant

The panel's AI (P56), on when `Panel.assistant` is in the shared props. Its absence hides everything below.

- **What loads with a page** is `AssistantButton` in the top bar and `AssistantOwner` in the layout, which owns the side panel, binds `Panel.assistant.keyBindings` (`mod+j` by default) and offers the page's own reference. Nothing else of it is in a page's chunks.
- **Its code** is `components/assistant/assistant.tsx` and what it imports, a chunk that starts with the intent: the button's pointer down or focus, the shortcut, or the palette's **Ask the assistant**.
- **The conversation** is core's `createConversation` (`./assistant`). It sends the new message alone, reads the AI SDK's UI message stream with `eventsource-parser` into the message (`createMessageReader`), and rebuilds it on the stream's `start`, since every stream replays its message. It follows a run that goes on after a reload, as the network comes back and as the tab shows again, and the browser keeps the conversation's ID by user and panel.
- **An answer** is Markdown through `renderAnswer`, which draws no image and no HTML, and links only within the panel. While its stream is read, its text shows as it comes, and as Markdown once it ends: Markdown reads the whole text, so drawing it at each delta costs more as the answer grows, and a long one would hold the page. The calls between two texts are the lines of one `Trace`, and each opens, once its call ends, to its arguments and to what the provider received (`toolCall`). An action's summary offers its Undo there, once. Proposals wait in the conversation, never in a modal, each an `Item` with its answer, and the user answers each or all.
- **The earlier conversations** are core's `createConversationList` in `components/assistant/conversation-history.*`, a popover from the header that is a sheet on a phone. It pages, renames and deletes, and starts from the top again when the conversation that its cursor names is gone. A dialog that a row's menu opens names its own `finalFocus`, since the menu that opened it has closed. A `404` of an open conversation calls `onGone`, which drops it from the browser's memory.
- **The thread** is the registry's `MessageScroller`, which keeps the question in view, follows the answer until the user scrolls up and offers the way back. Its log is `aria-live="off"`, since the assistant announces a run and its finished answer itself, once.
- **What a message shares** is a chip above the composer for each offer of core's `offerContext`: the page's list, record or screen (`page-offer.ts`), on by default; a list's selection, which the bulk bar offers; a form, which `useFormOffer` in `components/form/suggestions.tsx` offers. A selection and a form are off until the user turns them on. Core keeps the user's choice (`isShared`, `shareContext`) by the offer's type, resource and key while one of them shows, so another form, or the same one after a visit, starts from the default. An offer reads what it shares as the message goes, as a reference: a key, a selection as a bulk action sends it, a form's values without its passwords and files (`sharedFormValues`).
- **Suggestions** from `suggest-edits` reach the shared form through its offer (`suggestEdits`), into the form store's `suggestions`. A field shows its own with Accept and Dismiss, in `FieldSuggestion`, a chunk that loads with the first suggestion, and the form's banner offers both for all. A suggested Markdown or rich text draws through `renderAnswer` (`AnswerText` of `entries/rich-text.tsx`), never the field's own sanitizer, since the model wrote it. Accepting writes the value as the user would, and a field that the user edited since keeps the edit.
- **Interface messages** use `assistant.*` keys in both official locales.

### Screens

A screen is a page that the assistant composed, kept as queries and resolved for each viewer (`contract/v1/screens.schema.json`).

- **`ScreenView`** (`components/screens/screen-view.tsx`) draws `ScreenView`'s parts in order, by type: figures as `StatsOverview`, a chart, a table, a record's view, a host's widget, Markdown through `renderAnswer`, and a notice where a part is closed to the viewer. Each loads its data from its own `dataUrl` (`screenPartData`). Widths are `full`, `half` and `third` on a container-first grid, so a screen in the side panel stacks.
- **A table part** pages, sorts, searches and filters in place through `EmbeddedTable.source`, the table that loads on no page's props, as a select's table does. Its rows open their records. On a page it lies on a card, as a dashboard's does, and **Open the list** ends its heading's line with the same query.
- **In a conversation,** `ScreenOutput` draws `show-screen`'s screen at the panel's width, with **Open as a page** and **Save**, and **Replace** on the page of the user's own screen.
- **The pages** are `Halogen/Screens/Index`, the user's screens and the shared ones, and `Halogen/Screens/Show`, whose `ScreenActions` refresh, save a conversation's screen, save a copy of another user's, and give its owner share, pin, rename and delete, through `./screens`. A copy is a visit, whose `303` leads to it. Another user's screen keeps the words that the model wrote for its owner, so its header's description names the owner and the day it was saved, while its figures are the viewer's.

## A screen in an AI client

`vite.mcp.config.ts` builds `mcp/screen.html` and `mcp/main` into `dist/mcp/screen.html`, the document that an AI client draws `show-screen`'s answer with. It is one file with its scripts and styles in it, since the client's sandbox loads nothing. Core's `mcp-screen` holds what the renderers share: the client's bridge, its theme and variables, the data that stands for a server and the links that open through the client.

- **A card has no server.** Each part's data comes with the answer, and a request for anything else fails as a lost network does. A component that asks for more needs a stand-in in `mcp/`, which the config's aliases put in its place, as they do for an editable cell.
- **`notDrawn`** names the modules that no card has, such as forms and filters. A module that a card's part imports for one of them adds to every card's size, so add it there and compare the size that the build prints.
- **`@modelcontextprotocol/ext-apps`** is a dev dependency of each renderer, whose `mcp/main` hands its `App` to core's `mcp-screen`. Core depends on no SDK of the protocol, and no chunk of the panel holds one.
- **The client's variables** replace the tokens of `CLIENT_TOKENS`. `tokens.test.ts` holds them to `contrast.json` under Claude's values, and `mcp-screens.spec.ts` of the browser suite draws the card under the extension's own bridge and policy.
