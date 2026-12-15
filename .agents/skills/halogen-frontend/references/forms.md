# Forms

Core decides what a form holds, shows and sends. The renderer draws it.

## The session

`createFormSession(options)` in `packages/core/src/form-session.ts` returns `subscribe`, `getSnapshot` and `setOptions`. The snapshot is the `FormStore` that every field reads. `useFormStore({ components, operation, record, endpoint, live, actions, draft, draftKey, autosave })` binds it: it adds the translator and the toast, passes the options of each render to `setOptions`, and reads the store with `useSyncExternalStore`.

Three rules keep that binding cheap:

- Between two changes `getSnapshot` returns the same object. Its cache depends on the identity of the components, the operation, the record, the actions' states and the translator, and on whether an endpoint is there.
- `setOptions` tells no listener. The methods read the options when they run, so an endpoint written inline rebuilds nothing.
- The first listener starts following the page's requests and events, and the last one stops them and every timer. A session that nobody follows sends and writes nothing.

| Module | What it decides |
|---|---|
| `components.ts` | `shownComponents` and `shownFields`, for the operation |
| `form-values.ts` | The starting values, the derived ones with their `followers`, what is disabled or locked, the copy of a value |
| `form-patches.ts` | What the conditions and the server's patches make of each field, nested items included |
| `form-merge.ts` | The three-way merges: a save that another overtook, a record that changed while open, a partial save, what is typed during a save |
| `field-text.ts` | The required mark, the count of characters, and the ids that join a control with its help and its error |

## Drafts and autosave

The session owns both timers, and a renderer passes `draftKey` and `autosave` and draws `isDirty` and `autosave`'s status.

- **A draft** is the history entry's remembered state. Each write clones and encrypts the whole page, so one goes out `DRAFT_PAUSE` after the last change, before a visit (Inertia's `before`) and when the page becomes hidden (`visibilitychange`), never per keystroke.
- **A page that lands** (`success`, `error`, `clientVisit`) carries the state that Inertia read before it, so the draft is kept or forgotten again.
- **Back and forward** (`popstate`) drop the waiting write, since the browser already stands on the other page's entry.
- **A running save** forgets the draft, and a failed one, or one that the CSRF check refused, remembers it again. Passwords, uploads and the lists that hold them are never kept.
- **The autosave** waits `delay` after the last change that isn't to a field of `except`, where a live form puts its shared documents. Neither the form as it opens nor a restored draft starts it, and a failed one waits for the next change.

## Saving

- **What is sent** is `submitted`: never a locked or disabled field, nor one that a condition hides unless it has `dehydratedWhenHidden`. A field whose conditions never settle is left out and shows an error.
- **A conflict** is the server's answer to a stale version (D24). The session merges, saves again when no field conflicts, and leaves the rest to the user's choice.
- **Precognition** validates over the save's own endpoint with its `wrap`, for a wizard's step and as the user leaves a field.
- **The focus** goes to the first invalid control after a failed save (`useFocusFirstError`), and stays where it is while the user types.
- **An ended session** refuses the save, the autosave, the validation, the live change and the action with a `401`. The form keeps its values and stays unsaved, and [core's toast](../SKILL.md#an-ended-session) leads to the login.
- **What a save waits for:** the uploads, the live changes and every other request of the page.

## Live fields and form actions

A live field sends the form's state on change, on blur or after its debounce, and takes back patches and values. Only the latest answer applies, and never to a field that the user edited since. A form action posts the same state to `form-actions`, and the form takes its answer the same way. A `transform` runs in the browser alone.

## Drawing

- **`form-field.tsx`** gives a control its context, its label, its help and its placeholder. **`form-renderer.tsx`** draws the layouts, the content and the cards.
- **`form-chunks.ts`** maps each control that isn't in the form's own chunk. `preload` starts every chunk that the schema draws, those in a lazy layout included: as the page resolves, as the user reaches for an action, and as a form mounts that neither knew of.
- **A placeholder** has the size of what it stands for.
- **`pageCards`** puts each section on its own and the components between them in one card, on forms and infolists.
- **`grid.ts`** turns a schema's columns into container-sized tracks.
- **Labels** beside their controls, fused groups and tables of fields are CSS of `fields.css` and `fused-group.css` over the same markup.
- **A repeater and a builder** share `fields/item-list.tsx`. Each item has a store of its own over the form's, its fields' paths go through the item, and its fields' ids start with the item's path.
- **A list is keyed** by an item's stable key, never its index.

## Fields with rules of their own

| Field | Rule |
|---|---|
| Number, money | A spinbutton on a text input, read in the panel's formatting locale by `./number-input`. Text that the locale can't read is kept and refused by the server, and a large integer stays exact, as a string |
| Date, time | The store keeps the record's own value until the user changes it, so that another save keeps its precision. `./date-time` converts between the wire and the zone's date and time |
| One-time code | UI SDK's OTP input: one native input under the slots, which takes a pasted or autofilled code whole |
| Password | Starts empty, since a record never sends it |
| Select | Its options come with the schema, or from the field's `options` endpoint through UI SDK's async options |
| Code | One CodeMirror view for the field's life. The props that change reconfigure its compartments. Its highlighting reads the tokens |

## Uploads

`uploadFile({ panelPath, target, field, file, signal, onProgress })` sends a file to `{panel}/uploads` and returns a token, which takes the file's place in the form until the save. `target` is the contract's `UploadTarget`: what the form belongs to, as a resource with its record or action, or a page. A nested field names its path, as `speakers.photo`. Without a target the field uploads nothing.

- The store's `trackUpload` holds the save until the returned function ends the upload.
- `createUploadQueue` limits the uploads that run at once.
- `prepareImage` turns, crops and scales an image in the browser before it is sent. The server checks the type and the dimensions again.
- The field uses UI SDK's File Input for dropping, pasting and picking. The image editor loads when it opens.

## Rich content

- **The rich editor** is TipTap over HTML that the server sanitizes. Its toolbar is a UI SDK Toolbar below `--sticky-offset`, and its state is in `tools-context.tsx`.
- **Mentions and merge tags** open UI SDK's Trigger Menu. `mentions.ts` adapts TipTap to it, and the discussions' text field uses UI SDK's adapter.
- **A plugin's extensions** load from the registry before the editor is drawn, once for each set of plugins. One that fails is logged, and the editor works without it.
- **A custom block** has a form in a dialog, a preview that the server renders and a frame with its buttons.
- **The Markdown editor** is a textarea with a toolbar. Its preview goes through `marked` and then DOMPurify, and `withImageSources` gives the pending images their local URLs.
- **Collaboration** shares a Yjs document through `./collaboration`, over the record's channel and its `collaboration` endpoint.
- Markdown and rich text are drawn with the pattern `rich-content`.

## Multi-factor authentication and passkeys

`./multi-factor-authentication` holds WebAuthn's calls (`createPasskey`, `getPasskey`, `isPasskeySupported`) and the QR code. The login, the setup and the profile are forms with fixed fields on the same session. Recovery codes show once, in a dialog.
