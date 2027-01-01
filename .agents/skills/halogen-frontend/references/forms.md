# Forms

Core decides what a form holds, shows and sends. The renderer draws it.

## The session

`createFormSession(options)` in `packages/core/src/form-session.ts` returns the form's `FormStore` with `setOptions`. The store is one object for the form's life, and everything that a renderer does with a form goes through it:

| Member | Use |
|---|---|
| `subscribe`, `getSnapshot` | The whole form: a `FormSnapshot`, the same object until something changes |
| `getField(name)` | One field: its value, its state, its error, its patch and the assistant's suggestion, the same object until one of them changes |
| `item(list, index)` | One item of a repeater, or one block's data, as a `FormStore` of its own. It reads its part of the list's snapshot and writes through the list, and it gives the server its fields' paths. Its fields have no validation on blur: they validate with the save |
| `setLocale(locale)`, `setSecondLocale(locale)` | The content languages that the translatable fields show: one, or two side by side |
| `inLocale(locale)` | The same form with its translatable fields in that language, which the second of two inputs reads and writes through |
| `changeField`, `leaveField` | What a control runs as the user changes it and leaves it: the write, the live update and the validation |
| `suggest`, `acceptSuggestion`, `acceptSuggestions`, `dismissSuggestion`, `dismissSuggestions` | The assistant's suggested values, which the form shows until the user takes or drops them |

Four rules keep a keystroke to the fields that it reaches:

- The session publishes and never draws. A renderer follows `subscribe` and compares what it reads by identity, so a value that stays keeps its object: the states, the fields, the lists of conflicts, the items that a write leaves alone.
- `setOptions` publishes only when an option that the snapshot shows changed: the components, the operation, the record, the page's errors, the actions' states, the content locales, the translator, or whether an endpoint is there. An endpoint written inline publishes nothing.
- The first listener starts following the page's requests and events, and the last one stops them and every timer. A session that nobody follows sends and writes nothing.
- What a snapshot computes goes through `keepLast`, which answers the last result while its arguments stay the same.

`useFormStore({ components, operation, record, errors, endpoint, live, actions, draft, draftKey, autosave, locales, address })` opens the session with the translator and the toast, passes the options to `setOptions` as they change, and follows it for the component's life. React takes the options as an object, on each render, and Vue and Svelte as a function that returns them. `useFormSelector(store, select)` and `useFormField(store, name)` read it through `useSnapshot`. `entryStatesOn` names the page for which the server rendered the entries' values in `record`: only then do they draw HTML, and `entriesAsText` makes them text in any other form and in every item. On create and edit, a field that shows keeps its stored value, so the entry of its name draws the HTML under the record's `$html` (`entryValue`), and text where that has none (`entriesBesideFields`). A component selects what it shows and nothing more: a value of the snapshot, a primitive or a list. A handler reads `store.getSnapshot()` as it runs.

| Module | What it decides |
|---|---|
| `components.ts` | `shownComponents` and `shownFields`, for the operation |
| `form-store.ts` | The store's types, the snapshot of one field, what a change and a blur do |
| `form-item.ts` | The store of a list's item |
| `form-values.ts` | The starting values, the derived ones with their `followers`, what is disabled or locked, the actions that the browser runs alone |
| `form-patches.ts` | What the conditions and the server's patches make of each field, nested items included |
| `form-merge.ts` | The three-way merges: a save that another overtook, a record that changed while open, a partial save, what is typed during a save, a suggestion that a field edited since keeps out |
| `field-text.ts` | The required mark, the count of characters, and the ids that join a control with its help and its error |

## Drafts and autosave

The session owns both timers. A renderer passes `draftKey` and `autosave`, and draws the [form's status](#saving).

- **A draft** is the history entry's remembered state. Each write clones and encrypts the whole page, so one goes out `DRAFT_PAUSE` after the last change, before a visit (Inertia's `before`) and when the page becomes hidden (`visibilitychange`), never per keystroke.
- **A page that lands** (`success`, `error`, `clientVisit`) carries the state that Inertia read before it, so the draft is kept or forgotten again.
- **Back and forward** (`popstate`) drop the waiting write, since the browser already stands on the other page's entry.
- **What the user types while a create runs** goes to the edit page that it opens, as a draft under that page's key. `passDraft` holds it from Inertia's `onBeforeUpdate`, since the form shows before its page has an entry to keep it in.
- **A running save** forgets the draft, and a failed one, or one that the CSRF check refused, remembers it again. Passwords, uploads and the lists that hold them are never kept.
- **The autosave** waits `delay` after the last change that isn't to a field of `except`, where a live form puts its shared documents. Neither the form as it opens nor a restored draft starts it, and a failed one waits for the next change or, when the network dropped it, for the browser to be back online. A save of the user's own takes the changes that wait for it, so it ends the wait.

## Saving

- **What is sent** is `submitted`: never a locked or disabled field, nor one that a condition hides unless it has `dehydratedWhenHidden`. A field whose conditions never settle is left out and shows an error.
- **What the user types while a save runs** stays, unsaved, over the record as saved (`keepLater`), after a save of the user's own and an autosave alike. An item of a list merges field by field (`withSavedItems`), so that a password in it starts blank again.
- **The record's version** is `record.$version`. An edit sends it in `If-Match` as it came (`ifMatch`), never in the body, so a field may have any name.
- **A conflict** is the server's answer to a stale version (D24). The session merges, saves again when no field conflicts, and leaves the rest to the user's choice.
- **Precognition** validates over the save's own endpoint with its `wrap`, for a wizard's step and as the user leaves a field.
- **A save that failed** leaves its reason in `failure`: `offline`, `unreachable` or `refused`. `retry` sends the same save again with the latest values, as the user asks. `resume` does it as the browser is back online, for a save that never left (`offline`) or an edit whose version the server checks: an `unreachable` create may have been saved.
- **The status** beside the form's actions (`FormStatus`) is the first that holds of saving, `failure` with Retry, the count of `errors`, `isDirty` and the autosave's `saved`.
- **The focus** goes to the first invalid control after a failed save (`useFocusFirstError`), and stays where it is after an autosave. `focusError` sends the control the `invalid` event of the browser's own validation, which opens the tabs, the sections and the items around it.
- **An ended session** refuses the save, the autosave, the validation, the live change and the action with a `401`. The form keeps its values and stays unsaved, and [core's toast](requests.md#an-ended-session) leads to the login.
- **What a save waits for:** the uploads, the live changes, those whose request failed among them, a validation, a form action and a visit in flight.

## Live fields and form actions

A live field sends the form's state on change, on blur or after its debounce, and takes back patches and values. Only the latest answer applies, and never to a field that the user edited since. A form action posts the same state to `form-actions`, with what its modal collected as `input`, and the form takes its answer the same way. Its modal is `ActionModal` with the form's store in `options.form`, and its fields send no request of their own. A `transform` runs in the browser alone.

## The assistant's suggestions

A resource's form offers itself to the assistant while it shows (`useFormOffer` in `components/form/suggestions.tsx`), as a chip that is off until the user turns it on. A message that shares it carries the values of the fields that it shows, without a password, a file, or a list that holds either (`sharedFormValues` in `assistant-context.ts`). A locked record's form offers nothing.

- **`suggest-edits`'s values** come back through the offer (`suggestEdits` in `assistant-context.ts`), once for each call, to the form of their record. `suggest` keeps each in the store's `suggestions`, by field or by an item's field's path, and drops one for a field that the form doesn't show or that is locked. A translatable field's suggestion is for the locale that the form shows as it comes.
- **A field** shows its own under it with Accept and Dismiss, in `FieldSuggestion`, which only a form that got one loads. The form's banner (`SuggestionsBanner`) offers both for all.
- **A suggested Markdown or rich text** draws as the assistant's answers do, through core's `renderAnswer`: an image shows its text, HTML shows as written, and a link that leaves the panel shows its text alone. The field's own drawing allows images, which a host's policy may load from another site with no click.
- **Accepting** writes the value as the user would, through the store, so the save, the draft and the validation follow. Accept all leaves out a field that the user edited since the suggestion came, which keeps the edit, by `form-merge.ts`'s rule. The record changes when the user saves.

## Drawing

- **`form-renderer.tsx`** draws the layouts, the content and the cards. Each part is a component that selects what it shows: a layout whether it hides, a section whether a field of it has an error, a tab its counts.
- **`form-field.tsx`** gives a control its context, its label, its help and its placeholder. The `FormContext` that it reads is the same object until what the form draws changes, and its `operation` is the one to draw for, as a block's preview draws a View page's values.
- **`form-renders.test.tsx`** counts what a letter, an error and a write draw. A part that draws with every keystroke fails it.
- **`form-chunks.ts`** maps each control that isn't in the form's own chunk. `preload` starts every chunk that the schema draws, those in a lazy layout included: as the page resolves, as the user reaches for an action, and as a form mounts that neither knew of.
- **A field's frame** (`fields/field-frame.*`) holds its label, helper text and error, and loads with the form. Only the control in it waits for a chunk, behind a placeholder of its height. An editor and its placeholder share `--editor-min-height`, a code editor `--code-editor-min-height`. A control that costs less than its request, as a textarea, a radio or a checkbox list, has no chunk of its own.
- **The form's buttons** stand in `FormActionsBar`, docked at the window's end. A form of one card (`isOneCard` of `./page-cards`) holds them in the footer of `FormCard`: a page's but on a phone, and a resource's once it turns the docked bar off. A profile's form is one card at every width, since the panel's own sections follow it on the page. Its `titlesBeside` (`hasTitlesBeside`) sets the sections' titles beside the card, as those of the panel's sections, once both fit. A wizard's use the bar, docked on a phone alone.
- **`pageCards`** puts each section on its own and the components between them in one card, on forms and infolists. A form's cards keep `max-w-form`, but one that `fills`: cards beside an aside, or a card of lists and editors alone. A form's own `maxWidth` wins, through `formWidth`. `formPageWidth` gives the page the form's width where nothing else uses the rest, and `viewPageWidth` does so for a View page, whose cards fill the page they stand on.
- **`grid.ts`** turns a schema's columns into container-sized tracks.
- **Labels** beside their controls, fused groups and tables of fields are CSS of `fields.css` and `fused-group.css` over the same markup.
- **A repeater and a builder** share `fields/item-list.tsx`. The list follows how many items it holds, and each row its item's store, for its heading, its errors and its fields, whose ids start with the item's path.
- **A list is keyed** by an item's stable key, never its index.

## Fields with rules of their own

| Field | Rule |
|---|---|
| Number, money | A spinbutton on a text input, read in the panel's formatting locale by `./number-input`. Text that the locale can't read is kept and refused by the server, and a large integer stays exact, as a string. With `minorUnits`, the entry also moves the decimal point between what is typed and what the column counts, as text, so that no float changes a digit |
| Date, time | The store keeps the record's own value until the user changes it, so that another save keeps its precision. `./date-time` converts between the wire and the zone's date and time |
| One-time code | UI SDK's OTP input: one native input under the slots, which takes a pasted or autofilled code whole |
| Password | Starts empty, since a record never sends it |
| Select | Its options come with the schema, or from the field's `options` endpoint through UI SDK's async options |
| Code | One CodeMirror view for the field's life. The props that change reconfigure its compartments. Its highlighting reads the tokens |

## Uploads

`uploadFile({ panelPath, target, field, file, signal, onProgress })` sends a file to `{panel}/uploads` and returns a token, which takes the file's place in the form until the save. `target` is the contract's `UploadTarget`: what the form belongs to, as a resource with its record or action, or a page. A nested field names its path, as `speakers.photo`. Without a target the field uploads nothing.

- **A file field** uploads with `uploadToField` of core's `./image`. The form session holds each upload in `uploads`, by the field's path. The upload goes on while a tab or a step hides the field, follows its item as it moves, and stops when the item is deleted. As it ends, its token joins the value that the field holds then. The field only draws the uploads.
- **An editor or a host's field** writes the token itself. The store's `trackUpload` holds the save until the returned function ends the upload.
- `createUploadQueue` limits the uploads that run at once.
- `prepareImage` turns, crops and scales an image in the browser before it is sent. The server checks the type and the dimensions again.
- The field uses UI SDK's File Input for dropping, pasting and picking, and so do the editors through `fields/attachment-zone.*`. The image editor loads when it opens.

## Rich content

- **The rich editor** is TipTap over HTML that the server sanitizes. Core's `./rich-editor` holds its extensions, what each tool runs and shows (`RICH_TEXT_TOOLS`, `toolStates`) and how a value reads and is written (`toContent`, `toValue`). The renderer draws it: the toolbar, a UI SDK Toolbar below `--sticky-offset`, with an icon for each tool in `tool-icons.ts`, and its state in `tools-context.tsx`.
- **Mentions and merge tags** open UI SDK's Trigger Menu. Core's `editorAdapter` adapts TipTap to it, and the discussions' text field uses UI SDK's adapter.
- **A plugin's extensions** load from the registry before the editor is drawn, once for each set of plugins. One that fails is logged, and the editor works without it.
- **A custom block** is core's node `CustomBlock`, which the renderer extends with its view: a form in a dialog, a preview that the server renders and a frame with its buttons.
- **The Markdown editor** is a textarea with a toolbar. Its preview, as a Markdown entry, goes through core's `renderMarkdown` (`./markdown`), `marked` and then DOMPurify, and `withImageSources` gives the pending images their local URLs.
- **Collaboration** shares a Yjs document through `./rich-editor-collaboration`, over the record's channel and its `collaboration` endpoint.
- Markdown and rich text are drawn with the pattern `rich-content`.

## Multi-factor authentication and passkeys

`./multi-factor-authentication` holds WebAuthn's calls (`createPasskey`, `getPasskey`, `isPasskeySupported`, `isConditionalMediationAvailable`) and the QR code. The login page arms a conditional `getPasskey` for its login field's autofill, whose `autocomplete` it sets to `username webauthn`, and aborts it before the button's own ceremony. The login, the setup and the profile are forms with fixed fields on the same session. Recovery codes show once, in a dialog.
