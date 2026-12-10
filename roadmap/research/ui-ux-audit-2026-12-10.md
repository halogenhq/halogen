# A UI and UX audit of the React renderer through The Forge (2026-12-10)

- **Status:** research, proposed as phase P68 (`roadmap/phases/p68-ui-ux-polish.md`). Nothing in it is fixed yet: wave U refactors `packages/react` (P67 T67.5), and the fixes land after it.
- **Trigger:** the maintainer clicked through The Forge for under a minute and found three clear defects: the dashboard's date calendar, the venue form's postal code and city, and the venue's amenities. Three in a minute meant many more, and the maintainer asked for the whole list, with evidence.
- **Checkout:** `origin/main` at `3613b7510`, the demo built from it with the committed `crates/halogen-react/dist` bundle and The Forge's committed theme.
- **Count:** 84 issues after collapsing duplicates that share one cause.

## Method

- **The app.** The Forge served on port 8701 from a debug build, against a PostgreSQL database created for the audit (`halogen_uiaudit`, dropped at the end), with its own Reverb server on 10701, freshly migrated and seeded with the deterministic seed. Every persona of the `Role` enum logged in with the seed's credentials, the admin and the editor through their seeded authenticator secrets: Admin (English), Editor, Author, Contributor, Moderator (Vietnamese for the editor, the contributor and the moderator) and Viewer (`Europe/Berlin`), plus the invited author with an unverified email and guests for the auth pages.
- **Browsers.** Playwright 1.65.2 with Chromium 1255 for the full matrix, and WebKit 2388 (Safari's engine) at 1440 and 390 px for every main page and every confirmed issue where the engine could matter.
- **Matrix.** 1440, 1024, 768 and 390 px wide (390 as a touch device), each in light and dark mode through the panel's `appearance` cookie; 1280 and 834 px, and 640 CSS px at twice the scale for reflow, on a list and a form.
- **Checks.** A scripted sweep of every page kind at every width and theme measured page overflow, clipped text, elements past the viewport and ran axe-core 4.14.1 with the WCAG 2.2 A and AA rules; then each page and each interaction was looked at in screenshots. Keyboard-only passes tabbed through a list, a create form, an edit form with a modal action, the dashboard and the profile, comparing each control's focused and unfocused styles. Layout shift was measured with a `layout-shift` PerformanceObserver on first load and after a client-side visit, and loading states were held open with delayed responses. Right-to-left was simulated by setting `dir="rtl"` on the root, since The Forge has no right-to-left language; findings from it say so.
- **Baselines.** shadcn/ui's registry and docs (`.claude/references/ui`, `apps/v4/registry/bases/base` and `apps/v4/content/docs`), the installed UI SDK docs (`node_modules/@ui-sdk/react/docs`), and Filament 6.x's views and docs (`.claude/references/filament-6.x`).
- **Rigor.** Each issue was reproduced twice, in two runs, and its screenshot looked at before it was recorded, then traced to the code that causes it. Issues that share a cause are one issue with all their places. Screenshots are referenced by file name; they live outside the repository, in `.claude/worktrees/ui-audit-shots/` beside the HTML report (`index.html`), and aren't committed.

## Coverage

| Area | Pages and interactions | Chromium | WebKit |
|---|---|---|---|
| Shell and navigation | The sidebar expanded, collapsed and as a sheet on a phone, its folded Administration group and badges; the top bar, breadcrumbs, sub-navigation; the tenant menu and the switch to The Anvil; the user menu for each persona; impersonating and stopping; the offline banner and a failed visit; the shortcut sheet, the command palette and global search with results, long results and none; 404 and 403 pages inside and outside a tenant, in the portal and in a new tab | 1440, 1024, 768, 390; light and dark | 1440 and 390 |
| Auth and account | Staff login (callout, revealed password, errors, the throttle), forgot and reset password, email verification as the invited author, the MFA challenge, password confirmation, MFA set-up, the profile with its portrait, password, MFA, passkeys and AI access tokens (New token opened and cancelled), registering a publication, the magazine's `/login`, the portal's sign-up | 1440, 1024, 768, 390; light and dark | 1440 and 390 |
| Lists and tables | All 11 lists: posts (header chart, tabs, saved views, grouping), categories and tags (create and edit modals), comments (moderation queue by day, tabs, inline Approve and Spam, trash), media, meetups, venues, subscribers (header charts, filter sidebar, query builder, selection), issues, staff, website redirects; the moderator's "My spam sweep"; the portal's drafts. Search, single and multi-level sort, every filter kind, indicators and reset, pagination and infinite scroll, selection and "select all", bulk confirmations (cancelled), the column manager (toggle, reorder, pin, width, density), a saved view created and deleted, cards on a phone, editable cells (opened and escaped), row menus, export and import dialogs, empty states, loading skeletons | 1440, 1024, 768, 390; light and dark | 1440 and 390 |
| Forms and fields | Create and edit pages of posts, meetups, venues, staff, issues (wizard), subscribers, categories (modal), comments, media, redirects, Website › Settings, the portal's draft form; every field type on the coverage map, including the rich and Markdown editors, the code editor, uploads with the cropper, repeaters (cards and table), the builder, tags, key-value, toggle buttons, checkbox lists, radios, the colour picker, date, time and range pickers; empty and invalid submits, focus, read-only and disabled fields, long values, the unsaved-changes prompt | 1440, 1024, 768, 390; light and dark | 1440 and 390, light (the portal at 390 dark) |
| Records, actions and modals | View pages of every resource with a View, every entry type, record sub-pages (Comments, Tags, SEO preview, Contact details, Agenda), relation managers with their Create, Attach and Associate modals, header and row actions, menus, slide-overs, confirmations, the Schedule-a-meetup wizard, bottom sheets on a phone, ChangeRole and Invite staff up to their password confirmation, the discussion sheet | 1440, 1024, 768 light and dark; 390 dark | 1440 and 390 |
| Dashboards, widgets and custom pages | The dashboard with its Days and Section filters, the Audience overview with filters in a modal, every chart kind with tooltips and legends, the table widget, the next-meetup widget, the posts' and subscribers' header widgets, the venue's footer widgets; the Calendar, Activity, Website › Check a link | 1440, 1024, 768 light and dark; 390 dark | 1440 and 390 |
| Cross-cutting | axe-core on 46 page kinds in both themes at 1440 and 390 in both engines, and with each kind of overlay open; non-text contrast of every control kind in both themes; target sizes at 390 with a coarse pointer; Tab and Shift+Tab walks of five pages; layout shift on 8 page kinds; reflow at 1280, 834, 640 and 320 CSS px; a simulated right-to-left direction; cursors; reduced motion | as listed | every page at 1440 light and 390 dark, compared pixel by pixel with Chromium |

Personas: the admin throughout; the editor, the contributor and the moderator for Vietnamese; the author for the Contributor portal link; the viewer for read-only pages; the invited author for email verification; guests for the auth pages.

### What the audit couldn't cover

- **Writes to seeded records.** The audit shared one seed and wrote nothing it hadn't created, so it didn't run bulk actions, Approve in the table widget, ChangeRole past its password confirmation, Invite staff to the end, a dropped agenda reorder, optimistic actions or the conflict dialog.
- **Two people at once.** Presence avatars and live record changes need a second session logged in at the same time; the admin's and the editor's one-time codes are shared, so the audit didn't open a second one.
- **Database notifications with items.** No persona has one in the seed, and making one would need an action that notifies.
- **Outside calls.** Locate on map calls an outside geocoder, so it wasn't pressed.
- **Autosave recovery.** The draft-restored banner wasn't exercised.
- **Right to left.** The Forge has no right-to-left language; the direction was simulated by rewriting the catalog's `layout.direction` in the panel's responses.
- **Real devices and assistive technology.** No VoiceOver or NVDA pass, no real mobile Safari (WebKit at 390 with touch emulation instead), no CDP network throttling (delayed responses instead), and WebKit keyboard walks only in part, since WebKit skips buttons on Tab by default. Safari's contact AutoFill button doesn't render in Playwright's WebKit, so its cause was read from the input's attributes.


## Summary

| Severity | Meaning |
|---|---|
| blocker | The feature can't be used. |
| major | Clearly broken or wrong. |
| minor | Visibly off. |
| polish | A small refinement. |

| Area | blocker | major | minor | polish | Total |
|---|---|---|---|---|---|
| Auth and account | 0 | 0 | 4 | 3 | 7 |
| Dashboards, widgets and custom pages | 0 | 0 | 2 | 1 | 3 |
| Forms and fields | 1 | 4 | 14 | 6 | 25 |
| Lists and tables | 0 | 1 | 13 | 3 | 17 |
| Localization | 0 | 1 | 2 | 0 | 3 |
| Records, actions and modals | 0 | 0 | 5 | 5 | 10 |
| Shell and navigation | 0 | 2 | 13 | 4 | 19 |
| **Total** | **1** | **8** | **53** | **22** | **84** |

## Index

| ID | Severity | Area | Issue | Halogen or Forge |
|---|---|---|---|---|
| UX-001 | blocker | Forms and fields | Option-form and custom-block dialogs never submit: the browser GETs the page and discards the page form | Halogen |
| UX-002 | major | Forms and fields | Date picker calendar grid collapses: day numbers run together and the month arrows overlap the title | Halogen |
| UX-003 | major | Forms and fields | Toggle buttons lose their spacing: pressed buttons fuse into one bar and the unpressed one looks like a different control | Halogen |
| UX-004 | major | Forms and fields | FusedGroup breaks apart: the city drops to a second row, the borders misalign and the focus ring is clipped and doubled | Halogen |
| UX-005 | major | Forms and fields | Inline labels break: a hint action covers its input, the label wraps away from its asterisk, and a toggle lands in the label column apart from its own label | Halogen |
| UX-006 | major | Shell and navigation | Keyboard focus lands on controls hidden behind the sticky action bar and the sticky top bar (Focus Not Obscured) | Halogen |
| UX-007 | major | Shell and navigation | WebKit: after the user menu opens once, the top bar's Search, bell and avatar jump left by the menu's width and stay there | Halogen |
| UX-008 | major | Lists and tables | A focused table row's ring is hidden behind the pinned cells and has no sides | Halogen |
| UX-009 | major | Localization | Vietnamese staff get a half-English panel: The Forge's vi catalog covers 263 of Halogen's 982 strings, its own labels are English, and global search details can't be translated | Forge, with a Halogen gap |
| UX-010 | minor | Forms and fields | Wizard 'Next' that fails validation leaves the focus on Next instead of the first invalid field | Halogen |
| UX-011 | minor | Dashboards, widgets and custom pages | Typing only "From" in the dashboard's Days filter and pressing Apply silently does nothing | Halogen |
| UX-012 | minor | Records, actions and modals | Page-header action rules reach every child: the Discussion button stretches, header buttons take three heights, and a confirmation opened there is squeezed to one side | Halogen |
| UX-013 | minor | Forms and fields | Table repeater squeezes its unsized column to 44 px on a phone, so the agenda titles can't be read or edited | Halogen |
| UX-014 | minor | Shell and navigation | A logged-in user's error page outside a tenant is a dead end: no way back to the panel (nothing at all in a new tab) | Halogen |
| UX-015 | minor | Lists and tables | The pinned title column cuts its title and description mid-word with no ellipsis | Halogen |
| UX-016 | minor | Records, actions and modals | Password confirmation for a page action leaves the page and drops the modal and what was typed | Halogen |
| UX-017 | minor | Forms and fields | Time pickers in one form show 24-hour '18:00' and 12-hour '06 : 00 PM' side by side | Halogen |
| UX-018 | minor | Lists and tables | Date-range filter's two date boxes have no visible From/Until label or placeholder, and only the first has a calendar button | Halogen |
| UX-019 | minor | Forms and fields | Rich editor's sticky toolbar and the form's sticky table of contents stick at the same top and overlap | Halogen |
| UX-020 | minor | Auth and account | A single-file upload that holds a file offers no way to replace it, and its label points at nothing (profile Portrait) | Halogen |
| UX-021 | minor | Auth and account | New token modal has no Cancel button and its required Name has no required mark | Halogen |
| UX-022 | minor | Auth and account | Profile: AI access is a card inside a card, and it sits between the profile's fields and their Save button | Halogen |
| UX-023 | minor | Auth and account | Sign-up shows only the password's error on an empty submit, in English in the Vietnamese portal | Halogen |
| UX-024 | minor | Dashboards, widgets and custom pages | Calendar ignores the panel locale and lets one long title stretch a whole week row | Forge |
| UX-025 | minor | Forms and fields | A flat (nested) section has no space between its header and its fields, nor above its footer actions | Halogen |
| UX-026 | minor | Forms and fields | A slug derived from a Vietnamese name keeps its diacritics and then fails the slug's own format rule | Forge, with a Halogen gap |
| UX-027 | minor | Forms and fields | An upload rejected for its dimensions names the field 'file' instead of its label | Halogen |
| UX-028 | minor | Forms and fields | Create page heading title-cases the model label in every locale ('Tạo Bài Viết') | Halogen |
| UX-029 | minor | Forms and fields | Date, time, editor, date-filter, sub-navigation and table-of-contents controls draw a thin 1 px focus ring, unlike the 3 px halo of every other control, and the date input has no invalid ring | Halogen |
| UX-030 | minor | Forms and fields | Grid file previews are 40 px strips instead of square thumbnails | Halogen |
| UX-031 | minor | Forms and fields | Grouped ToggleButtons wrap onto a second row with the leading border and corners missing | Halogen |
| UX-032 | minor | Forms and fields | Postal code has no autocomplete token, so Safari's contact AutoFill guesses; and Thai postcodes are rejected | Forge |
| UX-033 | minor | Forms and fields | Required mark on radio, toggle-button and other legend-labelled fields is in the text colour, not red | Halogen |
| UX-034 | minor | Forms and fields | Rich editor link popover: URL input has no visible label or placeholder and doesn't take the focus | Halogen |
| UX-035 | minor | Lists and tables | Column manager lists and reorders the record-title column as if it moved, but the table always keeps it first | Halogen |
| UX-036 | minor | Lists and tables | Inline row action button group: the last button keeps a square end corner | Halogen |
| UX-037 | minor | Lists and tables | On a phone, a card's 'time ago' tooltip trigger has a 16 px tall target because its hit area is clipped by the truncating cell | Halogen |
| UX-038 | minor | Lists and tables | Phone card meta pairs sit on different baselines when a value holds a swatch, icon or copy button | Halogen |
| UX-039 | minor | Lists and tables | Phone cards break emails and URLs at any character beside a badge, making cards tall and ragged | Halogen |
| UX-040 | minor | Lists and tables | Phone cards with several row actions squeeze the content into half the card | Halogen |
| UX-041 | minor | Lists and tables | Query builder's “or” group controls repeat at every level with near-identical labels | Halogen |
| UX-042 | minor | Lists and tables | Sort-level badge '2' shows with no level 1 when the default sort's first column has no sort button | Halogen |
| UX-043 | minor | Lists and tables | Sortable column headers use a smaller font and sit 3 px off their column's cells | Halogen |
| UX-044 | minor | Lists and tables | Striped rows use the hover colour, so a striped row shows no hover and stripes are barely visible | Halogen |
| UX-045 | minor | Lists and tables | Toolbar actions render smaller than the search, Filters and View beside them | Halogen |
| UX-046 | minor | Localization | Validation messages stay English in a Vietnamese form, with the Vietnamese label lower-cased inside ('The tiêu đề field is required.') | laravel-rust and Halogen |
| UX-047 | minor | Localization | [Simulated RTL] A phone number in a tel text input displays with its digit groups reversed | Halogen |
| UX-048 | minor | Records, actions and modals | A nested resource's list subscribes to a channel that is always refused (403 on every visit) | Halogen |
| UX-049 | minor | Records, actions and modals | Modal footers order and stack their buttons differently by kind of modal | Halogen |
| UX-050 | minor | Records, actions and modals | Venue infolist is declared in two columns but every entry spans the full width | Forge |
| UX-051 | minor | Shell and navigation | A render hook's host element appears after first paint and pushes the whole edit page down 47 px (CLS ≈ 0.1) | Halogen |
| UX-052 | minor | Shell and navigation | Global search groups are headed by the lowercase, untranslated plural model label ('posts', 'meetups') | Halogen |
| UX-053 | minor | Shell and navigation | On a phone, the form's table of contents and the record sub-navigation keep mouse-sized targets (17 px and 36 px) where Halogen grows every target to 44 px | Halogen |
| UX-054 | minor | Shell and navigation | Pages outside the panels are unstyled HTML stubs; the 404 says 'Halogen demo' and never says Not found | Forge |
| UX-055 | minor | Shell and navigation | Record sub-navigation on a phone scrolls sideways with no cue, hiding its last items | Halogen |
| UX-056 | minor | Shell and navigation | Safari/WebKit CSP violation reports are rejected with 400, so the panel never logs them | Halogen |
| UX-057 | minor | Shell and navigation | Sheets' close button is named 'Close' in English whatever the panel's language | Halogen |
| UX-058 | minor | Shell and navigation | Sidebar badges sit 6 px above their item's centre on a touch screen | Halogen |
| UX-059 | minor | Shell and navigation | Tenant and user avatars are rounded squares with a circular border ring drawn over them | Halogen |
| UX-060 | minor | Shell and navigation | The keyboard-shortcut sheet opens with the focus ring on its 'Single-key shortcuts' switch | Halogen |
| UX-061 | minor | Shell and navigation | The pre-hydration loading shell does not match the app it hands over to: narrower sidebar, a different item list and positions, a different content inset | Halogen |
| UX-062 | minor | Shell and navigation | The sidebar's navigation jumps 56 px down on every full page load when the tenant menu's chunk arrives | Halogen |
| UX-063 | polish | Auth and account | AI access: "Connected clients" heading and description spacing differs from "Personal access tokens" | Halogen |
| UX-064 | polish | Auth and account | MFA challenge leaves a 48 px hole between Verify and 'Back to login'; auth pages style their secondary link two ways | Halogen |
| UX-065 | polish | Auth and account | The tenant registration page submits with 'Save changes' | Halogen |
| UX-066 | polish | Dashboards, widgets and custom pages | Stacked bar chart rounds every segment, leaving notches between stacked series | Halogen |
| UX-067 | polish | Forms and fields | A new repeater item is titled '3. Item 3' — the number is shown twice | Halogen |
| UX-068 | polish | Forms and fields | An invalid field colours the user's typed value red, not just its label and border | Halogen |
| UX-069 | polish | Forms and fields | Date range's time-zone note drops below the inputs when a field error shows | Halogen |
| UX-070 | polish | Forms and fields | Disabled radio option keeps a full-strength label | Halogen |
| UX-071 | polish | Forms and fields | Single-file upload's hint says 'Up to 2048 KB each' and doesn't state the image's required size or shape | Halogen |
| UX-072 | polish | Forms and fields | Table repeater's row actions and drag handle sit 6 px below the row's inputs | Halogen |
| UX-073 | polish | Lists and tables | Column manager's pin and move buttons are icons with no tooltip | Halogen |
| UX-074 | polish | Lists and tables | Import dialog's column-mapping selects have ragged widths, and the row limit prints as '10000' | Halogen |
| UX-075 | polish | Lists and tables | Subscribers' filter sidebar says 'Segment' twice: the collapsible section and the query builder inside it | Forge |
| UX-076 | polish | Records, actions and modals | Agenda (nested resource) sub-navigation item has no icon and its label is out of line; slot times show seconds | Forge |
| UX-077 | polish | Records, actions and modals | In a confirmation with an icon, the icon floats 64 px away from the heading and description | Halogen |
| UX-078 | polish | Records, actions and modals | Post View shows two sections both titled "Activity" | Forge |
| UX-079 | polish | Records, actions and modals | Record View without an infolist mixes two label styles and two label-to-value gaps | Halogen |
| UX-080 | polish | Records, actions and modals | Visibility IconEntry is an icon alone with a raw lowercase accessible name and no tooltip | Forge |
| UX-081 | polish | Shell and navigation | Error pages offer 'Go to dashboard' in a panel that has no dashboard | Halogen |
| UX-082 | polish | Shell and navigation | In Chromium the sticky action bar is tinted red-brown instead of the page's background | Halogen |
| UX-083 | polish | Shell and navigation | Loading placeholders are sized to --control-h (36 px) while every control they stand for is 32 px, so forms, filters and list tabs shift as chunks arrive | Halogen |
| UX-084 | polish | Shell and navigation | The impersonation banner puts 'Stop impersonating' on a second line at every width | Halogen |

## Blocker issues

### UX-001: Option-form and custom-block dialogs never submit: the browser GETs the page and discards the page form

- **Area:** Forms and fields, Select › OptionFormDialog; RichEditor › custom block dialog
- **Where:**
  - /admin/forge/posts/create — Tags › + (Create tag)
  - /admin/forge/meetups/create — Venue › + (Create venue)
  - every Select with create_option_form / edit_option_form (Post tags, Meetup venue_id, edit pencil)
  - /admin/forge/posts/create — Content › Insert a block › Meetup card › Apply (navigates to /admin/forge/posts/create?meetup_id=)
- **Steps:** 1. Open /admin/forge/posts/create and type a title. 2. Press the + beside Tags. 3. Fill Name and Handle (or leave them empty) and press Create in the dialog (or Enter in a field). Or: in Content, press Insert a block › Meetup card, then Apply.
- **Seen at:** 1440 px; light; Chromium
- **Screenshots:** `forms-optform-filled-1440-light-b.png`, `forms-optform-after-valid-1440-light-b.png`, `forms-optform-Create-a-record-for-Venue-open-1440-light-a.png`, `forms-rich-block-dialog-1440-light-a.png`, `forms-rich-block-empty-apply-1440-light-b.png`
- **Expected:** The option form posts to the select's option-form endpoint (option-form.tsx onSubmit → store.submit with errorBag 'optionForm'), shows its errors inside the modal, or closes with the new option chosen, and the page form keeps what the user typed.
- **Actual:** No request is sent to the option-form endpoint. The browser submits the dialog's <form> natively as a GET to the current URL (/admin/forge/posts/create?name=UIAudit+tag+b&handle=…, /admin/forge/meetups/create?name=&capacity=&address=…), the whole page reloads, the dialog vanishes, nothing is created, no validation shows, and every unsaved value of the page form (the typed title) is lost. Reproduced with empty and valid input, on the post's tags and the meetup's venue.
- **Severity:** blocker
- **Suspected cause (Halogen):** packages/react/src/components/fields/option-form.tsx:52-60 and :107-118 — the comment assumes 'The modal renders outside the page's form in the document', but ui-sdk's Dialog renders in place (node_modules/@ui-sdk/react/docs/components/dialog.md:527 'Dialogs render where you put them'), so the dialog's <form> is nested inside the page's <form> in the DOM (DOM path: FORM.contents < dialog-content < … < section-content < … < FORM (page)). A traced submit event bubbles from the inner form up to the element just inside the page form and stops there; React's onSubmit (preventDefault + stopPropagation) never runs, so the browser performs the default GET submission. Same pattern likely in rich-editor/block-dialog.tsx:109 (custom block dialog). Fix direction: render the dialog with `container` outside the page form (or use the submit button's `form` attribute / no nested <form>). Confirmed the same in packages/react/src/components/fields/rich-editor/block-dialog.tsx:103-110 (same comment, same nested <form>). The rich editor link popover (rich-editor/toolbar.tsx:572) passes container={document.body} and submits correctly, which shows the fix.
- **UI SDK:** A departure from UI SDK's documented popup placement. "Dialogs render where you put them and use the browser's top layer" (docs/components/dialog.md:527); "Keep a dialog containing a form outside any surrounding form, or move its content with container, to avoid nested forms" (docs/popups.md:97); "Inside another form, pass container so the popover's form doesn't nest in it" (docs/components/popover.md:102). option-form.tsx and block-dialog.tsx assume a portal.
- **Fix in:** T68.3

## Major issues

### UX-002: Date picker calendar grid collapses: day numbers run together and the month arrows overlap the title

- **Area:** Forms and fields, CalendarMonths (date, date-time and date-range pickers, date filters, dashboard filters)
- **Where:**
  - /admin/forge — dashboard filter Days › From/To
  - every DatePicker/DateTimePicker/DateRangePicker field (meetups, posts, issues)
  - every date filter in a list's filters
- **Steps:** 1. Log in as admin, open /admin/forge. 2. Click the calendar button in Days › From. 3. Look at the popup.
- **Seen at:** 1440, 390 px; light, dark; Chromium, WebKit
- **Screenshots:** `lead-k1-calendar-chromium-1440-light.png`, `lead-k1-calendar-webkit-1440-light.png`, `lead-k1-calendar-webkit-390-dark.png`
- **Expected:** A 7-column month grid of 32 px cells (shadcn Calendar: `[--cell-size:--spacing(7)]`, registry bases/base/ui/calendar.tsx), Previous and Next at the caption's ends beside a centred month title, weekdays one per column.
- **Actual:** The popup is 133 px wide; each day cell is as wide as its digits ("2930", "2021222324"), weekday headers run together ("SuMoTuWeTh") and the 18 px arrows sit on top of "December 2026". `--cell-size` computes to empty.
- **Severity:** major
- **Suspected cause (Halogen):** packages/react/src/components/patterns/calendar-months.tsx:32 — sets `--cell-size: var(--control-sm)`, a token that doesn't exist (tokens.css defines `--control-h-sm`, packages/core/css/tokens.css:49), so `size-(--cell-size)` and `px-(--cell-size)` are invalid and every cell shrinks to its content. One cause for every date picker.
- **UI SDK:** Not a departure. The parts follow the Calendar page's Composition (CalendarGrid, CalendarWeekdays, CalendarWeeks, CalendarDay), and UI SDK sizes nothing: "Components render no styles of their own" (skills/ui-sdk/references/styles.md). The cell size is Halogen's own variable, and it points at a token that doesn't exist.
- **Fix in:** T68.1

### UX-003: Toggle buttons lose their spacing: pressed buttons fuse into one bar and the unpressed one looks like a different control

- **Area:** Forms and fields, ToggleButtons
- **Where:**
  - /admin/forge/venues/1/edit — Amenities
  - every ToggleButtons field: its `style` prop always replaces the registry's `--gap`
  - /admin/forge/issues/6/edit — Schedule › Track opens (ToggleButtons::boolean)
  - /admin/forge/meetups/6/edit — Kind (Talk/Workshop/Social)
  - /admin/forge/posts/58/edit — Stage
- **Steps:** 1. Open /admin/forge/venues/1/edit. 2. Look at Amenities (three pressed, one not).
- **Seen at:** 1440, 390 px; light, dark; Chromium, WebKit
- **Screenshots:** `lead-k3-amenities-light.png`, `lead-k3-amenities-dark.png`, `forms-issue-track-opens-1440-light.png`, `forms-stage-wrap-1440-light.png`
- **Expected:** Separate outline toggles 8 px apart (`spacing={2}`), as shadcn's ToggleGroup with spacing draws them (registry bases/base/ui/toggle-group.tsx sets `--gap` from `spacing`), each with its own full radius and a consistent border whether pressed or not.
- **Actual:** `gap` computes to `normal` (0): the three pressed buttons touch and read as one blue bar with no separators, their 6 px corners meeting in notches, while the unpressed one keeps its grey border, so the group looks like two different controls.
- **Severity:** major
- **Suspected cause (Halogen):** packages/react/src/components/fields/toggle-buttons.tsx:67 — passes `style={layout?.style}` (undefined without columns), and the registry's ToggleGroup spreads `{...props}` after its own `style={{'--gap': spacing}}` (packages/react/src/components/ui/toggle-group.tsx:45,50), so `--gap` is dropped. Pass the style only when there is a layout, or merge `--gap` into it.
- **UI SDK:** Not a departure from UI SDK's Toggle Group, which is used as toggle.md documents ("Put toggles in a ToggleGroup … to share a value and arrow-key navigation"). The spacing is the shadcn registry wrapper's `--gap` inline variable, which Halogen's caller overwrites. The skill's rule applies: "Style from state. Target data-slot and state attributes like data-open or data-pressed, and the CSS variables each component lists" (SKILL.md).
- **Fix in:** T68.2

### UX-004: FusedGroup breaks apart: the city drops to a second row, the borders misalign and the focus ring is clipped and doubled

- **Area:** Forms and fields, FusedGroup
- **Where:**
  - /admin/forge/venues/1/edit — Address › Postal code and city
  - /admin/forge/venues/create
- **Steps:** 1. Log in as admin, open /admin/forge/venues/1/edit. 2. Look at Postal code and city. 3. Tab into the postal code, then into the city. 4. Submit a 5-digit postal code to see the invalid state.
- **Seen at:** 1440, 1024, 390 px; light, dark; Chromium, WebKit
- **Screenshots:** `lead-k2-fused-focus-light.png`, `lead-k2-fused-focus-city-dark-run2.png`, `lead-k2-390-dark-webkit.png`
- **Expected:** One box, postal code then city side by side on one row with a single shared border and one focus ring around the focused part (shadcn InputGroup/ButtonGroup joined controls; Filament's FusedGroup keeps its fields on one row, packages/schemas/resources/views/components/fused-group.blade.php).
- **Actual:** At a 510 px column the group's `columns(3)` becomes 2 columns (`{default:1, md:2, 2xl:3}`) while the city's `column_span(2)` only applies from `2xl`, so the postal code takes one of two columns (255 px) and the city wraps to a full-width second row, offset 1 px by `-ms-px`. The wrapper's `overflow-hidden` clips the 3 px focus/invalid ring on three sides, so it shows only as a doubled line on the right edge and the bottom. At 390 the two boxes stack with a double border between them.
- **Severity:** major
- **Suspected cause (Halogen):** crates/halogen-schema/src/components/responsive.rs:261 (a bare `columns(n)` reflows by 14rem steps, which a fused control must not) with crates/halogen/src/form/layouts/fused_group.rs:47; packages/react/src/components/layouts/fused-group.tsx:37-38 (the -ms-px overlap assumes one row; `overflow-hidden` clips the controls' ring). Fix: a fused group keeps one row (its own grid without container steps) and draws the ring on the group (`has-focus-visible`) instead of clipping the control's.
- **UI SDK:** Not a UI SDK component: FusedGroup is Halogen's layout over registry Inputs.
- **Fix in:** T68.2

### UX-005: Inline labels break: a hint action covers its input, the label wraps away from its asterisk, and a toggle lands in the label column apart from its own label

- **Area:** Forms and fields, inline_label layout (Section::inline_label) with hint actions and Toggle
- **Where:**
  - /admin/forge/website/settings — Publication › Contact email (Send a test email)
  - /admin/forge/website/settings — Publication › Open new posts for comments (Toggle)
  - /admin/forge/website/settings as viewer (read-only): text fields stack their labels while the toggle keeps the inline grid, its label wrapped in the narrow column and Yes 250 px away
  - /admin/forge/website/settings › Publication › Contact email 'Send a test email'
  - /admin/forge/website/settings — Publication › Contact email ("Send a test email" hint action) and "Open new posts for comments" toggle
- **Steps:** 1. Open /admin/forge/website/settings at 1024 or 1440 as admin. 2. Look at Contact email and the comments toggle in Publication.
- **Seen at:** 1440, 1024 (fine at 390, where labels stack), 1024 (47 px overlap), 1440 (10 px overlap), fine at 1280 and 390, 1024, 768 (390 is fine: the label stacks) px; light, dark; Chromium
- **Screenshots:** `forms-settings-inline-1024-light.png`, `forms-settings-inline-1440-dark.png`, `forms-settings-errors-full-admin-1440-light-a.png`, `forms-settings-inline-390-light.png`, `forms-settings-top-viewer-1440-light-a.png`, `shell-settings-hintaction-1024-dark.png`, `shell-toast-1440-light-chromium.png`, `records-settings-publication-chromium-1024-dark-a.png`, `records-settings-publication-chromium-1024-dark-b.png`, `records-settings-publication-chromium-768-light-a.png`, `records-sw-chromium-website_settings-1440-light.png`
- **Expected:** With an inline label, the label column holds the label (wrapping cleanly) and the hint/hint action sits where it fits without covering the control (Filament's inline label puts hints with the label but within its column, or above the field); a toggle keeps its label beside it as it does when stacked (390 shows it right).
- **Actual:** The heading row (label + required mark + 'Send a test email') is forced into the 1/3 label column: 'Contact* email' wraps with the asterisk mid-label, and the hint action button runs out of the column over the input (button 621–746 px vs input from 699 px at 1024; 919–1044 vs 1034 at 1440), covering the typed address. The Toggle's switch lands in the label column and its label 'Open new posts for comments' in the control column, ~150 px apart.
- **Severity:** major
- **Suspected cause (Halogen):** packages/react/src/components/form-renderer.tsx:962-968 — inlineLabel() puts the field's first child (FieldHeading's whole row, hint and hint actions included) in col 1 and everything else in cols 2-3, with no overflow handling for the hint, and applies the same grid to Toggle/Checkbox fields whose first child is the control itself rather than a heading.
- **Fix in:** T68.4

### UX-006: Keyboard focus lands on controls hidden behind the sticky action bar and the sticky top bar (Focus Not Obscured)

- **Area:** Shell and navigation, sticky-action-bar pattern / form scroll container (no scroll-padding)
- **Where:**
  - /admin/forge/posts/create — the aside's 'Search engines' section collapse button: 99% covered when tabbed to (WCAG 2.4.11 fail: entirely hidden)
  - /admin/forge/venues/1/edit — Amenities › Wi-Fi toggle: 41% covered, its focus ring and bottom half under the bar
  - every create/edit form with a sticky action bar: the browser scrolls a tabbed-to control just into the viewport, i.e. under the bar
  - /admin/forge/posts/58/edit — Shift+Tab upward: Stage › Draft toggle, Tags combobox and its + button end entirely under the sticky top bar and the sticky section links (Content / Publishing / Search engines)
  - /admin/forge/venues/1/edit — Shift+Tab upward: Address input (1440) and Key-value Detail/Value/Delete row 1 (390) entirely under the 56 px top bar
- **Steps:** 1. Open /admin/forge/posts/create at 1440×900. 2. Press Tab from the title through the form until 'Search engines' (the aside section's toggle) is focused. 3. The page doesn't scroll it above the bar; it sits under 'Create / Create & create another / Cancel'. 4. Same on /admin/forge/venues/1/edit when Tab reaches the Amenities toggle group. 5. From Save changes press Shift+Tab repeatedly on /admin/forge/posts/58/edit: Draft/Tags are focused at y≈14–22 px, under the 56 px top bar.
- **Seen at:** 1440 (also 390, where the bar is taller) px; light, dark; Chromium (WebKit skips buttons on Tab by default, same geometry when focused)
- **Screenshots:** `cross-kb-_admin_forge_posts_create-72-light-1440.png`, `cross-kb-obscured-search-engines-light-crop.png`, `cross-kb-obscured-search-engines-dark-crop.png`, `cross-kb-_admin_forge_venues_1_edit-38-light-1440.png`, `cross-kb-obscured-amenities-dark-crop.png`, `cross-kbup-_admin_forge_posts_58_edit-1440-20.png`, `cross-kbup-obscured-topbar-crop.png`
- **Expected:** A focused component is not entirely hidden by author-created content (WCAG 2.2 SC 2.4.11, AA) and ideally fully visible (2.4.12). The standard fix is `scroll-padding-bottom` (and `scroll-padding-top` for the sticky top bar) on the scrolling element equal to the bar's height.
- **Actual:** Focus moves to the button but the element (and its focus ring) stays behind the sticky bar: overlap fraction 0.99 for 'Search engines', 0.41 for the Wi-Fi toggle; elementFromPoint at the focused button's centre returns the sticky bar.
- **Severity:** major
- **Suspected cause (Halogen):** packages/core/css/patterns/sticky-action-bar.css:7-20 — the bar is `position: sticky; bottom: 0` with a translucent background, and nothing sets scroll-padding: grep finds no scroll-padding/scroll-margin in packages/core/css or the shell (packages/react/src/layouts/app-layout.tsx). The sticky top bar has the same gap for Shift+Tab upward. The form's sticky table of contents (packages/react/src/components/layouts/table-of-contents.tsx:22, `sticky top-topbar`) adds another band that hides controls scrolled up under it.
- **Fix in:** T68.6

### UX-007: WebKit: after the user menu opens once, the top bar's Search, bell and avatar jump left by the menu's width and stay there

- **Area:** Shell and navigation, Top bar actions + user menu (DropdownMenuContent rendered in place)
- **Where:**
  - Every panel page's top bar (admin, editor…), WebKit; seen on /admin/forge
- **Steps:** 1. In WebKit (Playwright), open /admin/forge at 1440 or 390. 2. Click the avatar. 3. Press Esc (or pick an item that doesn't navigate).
- **Seen at:** 1440, 390 px; light, dark; WebKit (Chromium unaffected)
- **Screenshots:** `shell-topbar-webkit-after-usermenu-1440.png`, `shell-usermenu-admin-390-light-webkit.png`, `shell-usermenu-admin-390-dark-chromium.png`
- **Expected:** The actions stay right-aligned while the menu is open and after it closes, as in Chromium; the menu opens under the avatar, aligned to its end.
- **Actual:** The `.ms-auto` actions box grows from 300 to 532 px (the 224 px menu + 8 px gap) as soon as the menu opens: Search moves from x=1108 to x=876 at 1440, from 266 to 69 at 390, so the menu opens from the left edge (x=8) instead of under the avatar. After the menu closes and its nodes are removed, the box keeps 532 px until the next Inertia visit re-renders the header (verified: back to 1108 after visiting Posts). The tenant menu in the sidebar header does not shift.
- **Severity:** major
- **Suspected cause (Halogen):** packages/react/src/components/nav-user.tsx:121-187 renders DropdownMenuContent (@ui-sdk/react 0.1.0-beta.24 menu, fixed-position in-place popup) as a flex item inside the header's `ms-auto flex` actions box (components/app-sidebar-header.tsx:92); WebKit counts the fixed popup in the flex container's intrinsic width and doesn't relayout when it's removed. Either the popup must not be a flex item there (wrap trigger+menu in a non-flex element / portal) or the UI SDK must take it out of the flow for WebKit.
- **UI SDK:** Related to UI SDK's in-place rendering: "Menus render in place and use the top layer" (docs/components/menu.md:625), and "The top layer takes it out of the parent's layout" (docs/popups.md:7). WebKit still counts the open MenuContent as a flex item of the top bar's actions box, against that documented behaviour, so it may be a UI SDK or WebKit bug to report; Halogen can avoid it with MenuContent's `container`.
- **Fix in:** T68.6

### UX-008: A focused table row's ring is hidden behind the pinned cells and has no sides

- **Area:** Lists and tables, DataTable row (keyboard focus)
- **Where:**
  - /admin/forge/posts — the ring stops at the pinned checkbox+Title cells and the pinned actions cell
  - /admin/forge/categories — the ring covers only Slug…Posts; the checkbox, Name (pinned title) and actions cells show none
  - every list whose rows take focus (row click / record URL)
- **Steps:** 1. Open /admin/forge/categories. 2. Tab from the search past the headers into the first row.
- **Seen at:** 1440, 1024 px; light; Chromium
- **Screenshots:** `lists-focus-row-categories-light-chromium.png`, `lists-focus-row-posts-light-chromium.png`
- **Expected:** The focused row shows a complete ring around the whole row (WCAG 2.4.7 / 2.4.11: the indicator isn't obscured), drawn above the sticky cells.
- **Actual:** The row's outline (outline-2, -outline-offset-2 on the <tr>) is painted under the sticky pinned <td>s, whose opaque bg-background covers it, so only top and bottom lines between the pinned columns show — on categories the ring starts at 'news' and ends before the actions.
- **Severity:** major
- **Suspected cause (Halogen):** packages/react/src/components/data-table.tsx:1551 puts the focus outline on the <tr>; the pinned cells (PINNED_CELL bg-background, packages/react/src/components/data-table.tsx:1748-1749, sticky with z-1) paint over it. Draw the ring on a pseudo-element of the row/first cell above the pinned cells, or give pinned cells the ring segments.
- **Fix in:** T68.5

### UX-009: Vietnamese staff get a half-English panel: The Forge's vi catalog covers 263 of Halogen's 982 strings, its own labels are English, and global search details can't be translated

- **Area:** Localization, Forge translations (resources/lang/halogen/vi.json, navigation and resource labels)
- **Where:**
  - Command palette — 'Command palette', 'Go to a page, create a record…', 'Pages', 'Actions', 'Help', 'Keyboard shortcuts', 'N results', 'No results.' (editor, moderator)
  - Keyboard shortcut sheet (?) — entirely English
  - Tenant menu — 'Switch to', sr-only 'Switch tenant'
  - User menu — 'Profile', 'Style guide' beside Vietnamese 'Giao diện', 'Sáng', 'Tối', 'Đăng xuất'
  - Sidebar — 'Newsroom', 'Posts', 'Categories', 'New post', 'Comments', 'Media', 'Events', 'Meetups', 'Venues', 'Calendar', 'Meetups this week', 'Audience', 'Overview', 'Subscribers', 'Issues', 'Administration' next to 'Bảng điều khiển'
  - Dashboard filter — 'Days', 'From', 'To'
  - Global search details — 'Author:', 'Category:', 'Venue:', 'Date:' and the meetup date as '12 Aug 2026, 18:00', fallbacks 'Uncategorized'/'Online'
  - Network banner/toasts (network.offline, network.visit_failed, network.retry), MFA and profile strings (auth.multi_factor.*), tenancy menu search — all missing keys
  - /admin/forge/comments as moderator — search placeholder 'Search Author hoặc Body', 'View', 'Views: My spam sweep', the views menu ('Save as a view…', 'Rename…', 'Delete…')
  - /write/forge/drafts as contributor — 'Search Tiêu đề', 'View'
  - every list for the editor/moderator/contributor personas
- **Steps:** 1. Log in as the editor or moderator (locale vi). 2. Open /admin/forge, press ⌘K, press ?, open the tenant and user menus.
- **Seen at:** 1440, 390 px; light, dark; Chromium
- **Screenshots:** `shell-palette-rust-editor-390-dark-chromium.png`, `shell-vi-editor-shortcuts.png`, `shell-vi-editor-usermenu.png`, `shell-vi-editor-tenant.png`, `lists-moderator-comments-1440-light-chromium.png`, `lists-moderator-views-menu.png`, `lists-contributor-drafts-1440-light-chromium.png`
- **Expected:** examples/demo/README.md:388 — 'the panel speaks the staff member's locale': a Vietnamese editor reads the shell in Vietnamese, as the login, the 404 page and the drawer already are.
- **Actual:** Mixed language on every screen. Comparing crates/halogen/resources/lang/en.json with examples/demo/resources/lang/halogen/vi.json: 719 keys missing (forms 163, table 158, auth 103, ai 55, actions 39, discussions 38, activity 32, shortcuts 15, command_palette 9, tenancy 7, network 4, global_search 4, …). The Forge's own navigation groups, resource labels and dashboard filter are English literals.
- **Severity:** major
- **Suspected cause (Forge, with a Halogen gap):** examples/demo/resources/lang/halogen/vi.json is incomplete (no boot check for the panel's catalog, unlike the portal's, README:394); examples/demo/src/admin/** declares English labels; examples/demo/src/admin/resources/posts.rs:87-91 and meetups.rs:58-64 return English detail labels and an English strftime('%-d %b %Y, %H:%M') in the server's time zone. Halogen side: crates/halogen/src/global_search.rs:230 takes detail labels as `&'static str`, so a resource can't translate them per request.
- **Fix in:** T68.8

## Minor issues

### UX-010: Wizard 'Next' that fails validation leaves the focus on Next instead of the first invalid field

- **Area:** Forms and fields, Wizard
- **Where:**
  - /admin/forge/issues/create — Compose step › Next with Number and Subject empty
- **Steps:** 1. Open /admin/forge/issues/create. 2. Press Next (click or Enter) without filling the step.
- **Seen at:** 1440 px; light; Chromium
- **Screenshots:** `forms-issue-step1-errors-1440-light-a.png`
- **Expected:** As a resource form's save does (redirects create focuses from_path), the first invalid field of the step (Number) takes the focus so a keyboard or screen-reader user lands on the error; the wizard's own doc says the errors 'show and take the focus'.
- **Actual:** The errors and the step's '2 errors' show, but document.activeElement stays the Next button.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/hooks/use-focus-first-error.ts:14-28 only focuses after `processing` goes true→false (a save). The wizard's Next validates through `validate(fields, …)` (packages/react/src/components/layouts/wizard.tsx:93-97), which sets `validating`, not `processing`, so nothing focuses the step's first error; the wizard doc comment (wizard.tsx:46) promises the errors "take the focus".
- **UI SDK:** Not a UI SDK component: the wizard is Halogen's own on Tabs.
- **Fix in:** T68.4

### UX-011: Typing only "From" in the dashboard's Days filter and pressing Apply silently does nothing

- **Area:** Dashboards, widgets and custom pages, DashboardFilters / DateRangePicker
- **Where:**
  - /admin/forge — filters "Days" From/To
  - /admin/forge/audience — Filters popover (same form)
- **Steps:** 1. Open /admin/forge. 2. Type 12/01/2026 in From, leave To empty. 3. Press Apply.
- **Seen at:** 1440 px; light; Chromium
- **Screenshots:** `records-dash-filter-applied-a.png`, `records-dash-filter-both-a.png`
- **Expected:** Either the start date alone filters (from that day on), or the form says that To is needed; the visible value and the applied filters agree.
- **Actual:** The visit goes out with no filters (URL stays /admin/forge, requests carry no filters[from]); From keeps showing 12/01/2026 as if applied, with no message. With both dates the URL gets filters[from]&filters[to] and the widgets filter.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/fields/date-range-picker.tsx:74-82 — the typed dates reach the form store only through the range DatePicker's onValueChange, which reports a complete range, so a lone start is never stored (suspected; the From input shows it, the store does not).
- **UI SDK:** UI SDK behaves as documented: "The range is null until both ends are valid" (docs/components/date-picker.md:193). Halogen relies on it and gives no feedback when only one end is typed.
- **Fix in:** T68.1

### UX-012: Page-header action rules reach every child: the Discussion button stretches, header buttons take three heights, and a confirmation opened there is squeezed to one side

- **Area:** Records, actions and modals, PageHeader actions (page-header.css) with in-place popups
- **Where:**
  - /admin/forge/posts/58 (every post View and Edit page with a discussion)
  - /admin/forge/venues/1/edit — More › Delete
  - every edit/view page whose header action asks for confirmation (More › Delete); the same Delete from a list row's menu is drawn correctly
- **Steps:** 1. Open a post View page. 2. Look at the row of header actions beside or under the title.
- **Seen at:** 1440, 1024, 768, 390, 1440 (any width where the header's container is ≥ 32rem) px; light, dark; Chromium, WebKit
- **Screenshots:** `records-header-actions-1440-a.png`, `records-header-actions-390-a.png`, `records-header-actions-390-b.png`, `cross-alertdialog-ltr-chromium.png`, `cross-alertdialog-ltr-webkit.png`, `cross-rowdialog-delete-light.png`, `cross-rtl-dialog-crop.png`
- **Expected:** The Discussion button is as wide as its content, sits with the other header actions with the toolbar gap, and every header button shares one size (shadcn Button size "sm", h-7, as the action triggers use).
- **Actual:** Discussion grows to 164 px at 1440 (label centred in an empty box) and to 100 px at 390, where it shows only its icon and butts straight against Publish with no gap; it is 32 px tall while Publish, Change author, Preview and Edit are 28 px and the toolbar's "More" button is 32 px. At 390 the wasted width also pushes Change author and Preview into "More".
- **Severity:** minor
- **Suspected cause (Halogen):** packages/core/css/patterns/page-header.css:62-74 — `.page-header-actions > * { flex: 1 1 auto; justify-content: flex-end }` is meant for wrapped buttons on a narrow header, yet matches every child at every width, including the DiscussionButton and an open AlertDialog, which UI SDK renders in place among those children; the dialog's header and footer inherit `justify-content: flex-end`. Scope the rule to the narrow container query and skip open popups (`> :not([popover])`).
- **UI SDK:** A departure from UI SDK's popup guidance for the confirmation part: "A parent's rules for its children, like & > * or :first-child … also match open content that sits among those children. The top layer takes it out of the parent's layout, not out of its selectors. Write those rules to skip open content, which carries popover, like & > :not([popover]), or render it somewhere else with container" (docs/popups.md:7).
- **Fix in:** T68.3

### UX-013: Table repeater squeezes its unsized column to 44 px on a phone, so the agenda titles can't be read or edited

- **Area:** Forms and fields, Repeater::table
- **Where:**
  - /admin/forge/meetups/6/edit — Agenda at 390
- **Steps:** 1. Open /admin/forge/meetups/6/edit at 390 px. 2. Scroll to Agenda.
- **Seen at:** 390 px; light, dark; Chromium
- **Screenshots:** `forms-agenda-phone-390-dark.png`, `forms-agenda-phone-390-light.png`
- **Expected:** The table scrolls sideways with every column wide enough to use (the code already gives sized columns a min width so 'a narrow form scrolls the table'); the unsized Title column keeps a usable minimum too, or the repeater falls back to stacked items on a phone.
- **Actual:** Starts at (10rem) and Minutes (8rem) keep their widths while the Title input shrinks to 44.5 px, showing 'Doo', 'Cor', 'WA'; the table does scroll (445 vs 306 px) but the scroll room goes to the fixed columns.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/fields/repeater.tsx:426-433 — only columns with a `width` get a min-width; a column without one has none, and its input is min-w-0, so table-layout auto collapses it. Forge sets widths on Starts at and Minutes only (examples/demo/src/admin/resources/meetups.rs:259-261).
- **Fix in:** T68.4

### UX-014: A logged-in user's error page outside a tenant is a dead end: no way back to the panel (nothing at all in a new tab)

- **Area:** Shell and navigation, Error page (non-member branch)
- **Where:**
  - /admin/nope as the admin (404)
  - /admin/zzz/posts as the admin (404, unknown tenant)
  - /admin/new as the editor (403 'The publisher's admins look after its titles.')
- **Steps:** 1. Logged in as the admin, open /admin/nope in a new tab (or follow a stale link). 2. Look for a way to continue.
- **Seen at:** 1440, 390 px; light; Chromium
- **Screenshots:** `shell-err-newtab-admin_admin_nope.png`, `shell-new-editor-1440.png`, `shell-err-admin-_admin_nope-1440-light.png`
- **Expected:** A logged-in user gets a link to the panel's home (their default tenant), as members get 'Go to dashboard' inside a tenant; Filament's error pages keep the panel shell or a home link.
- **Actual:** The page shows status, title and message only. 'Go back' appears only when history.length > 1; opened in a new tab (history.length 1, verified) there is no button or link at all, and the guest 'Log in' button is not offered either because the user is logged in.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/pages/Error.tsx:33-49 — `member` (isMember) is false outside a tenant, so the dashboard link is skipped, and the fallback renders only `panel.loginUrl`, which a logged-in user's page doesn't carry; nothing points at panel.homeUrl/panel.path.
- **Fix in:** T68.6

### UX-015: The pinned title column cuts its title and description mid-word with no ellipsis

- **Area:** Lists and tables, DataTable title cell
- **Where:**
  - /admin/forge/posts at 768 and 1024 — 'The case for zero-downtime' (deploys cut), description 'Why The Forge thinks zero-downt'
  - any list whose title column carries a description or wraps, in a container under @3xl (max-w-48)
- **Steps:** 1. Open /admin/forge/posts at 768 (or 1024). 2. Read the Title column.
- **Seen at:** 768, 1024 px; light, dark; Chromium, WebKit
- **Screenshots:** `lists-posts-title-clipped-768-light-chromium.png`, `lists-posts-title-clipped-1024-dark-webkit.png`
- **Expected:** A title that doesn't fit wraps within the column or ends in an ellipsis with its full text reachable (tooltip), as the rest of the list's truncated text does.
- **Actual:** The wrapper is 192 px with overflow hidden and text-overflow: ellipsis, but its text sits in nested blocks (title + whitespace-normal description), so nothing gets an ellipsis: the title loses 'deploys' and the description is sliced at 'zero-downt' with no hint that text is missing.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/data-table.tsx:1951 — 'max-w-48 truncate @3xl:max-w-80' on a div around block children; text-overflow only applies to the div's own inline content. The description is whitespace-normal (packages/react/src/components/columns/text-column.tsx:170).
- **Fix in:** T68.5

### UX-016: Password confirmation for a page action leaves the page and drops the modal and what was typed

- **Area:** Records, actions and modals, PageAction requires_password_confirmation (InviteStaff)
- **Where:**
  - /admin/forge/website/settings — Tools › Invite staff › Send invitations
- **Steps:** 1. Website › Settings › Tools › Invite staff. 2. Type a name (or nothing) and press Send invitations. 3. On "Confirm it's you" press Cancel.
- **Seen at:** 1440, 390 px; light, dark; Chromium
- **Screenshots:** `records-invite-staff-chromium-1440-light-a.png`, `records-invite-submit-1440-light-a.png`, `records-invite-submit-390-dark-a.png`
- **Expected:** The identity check happens inside the action's modal (or before it opens) and returns to the filled modal; the input is validated before asking for a code (Filament asks for the password in the action modal itself).
- **Actual:** The POST is answered 303 to /admin/confirm-password, a full page that replaces the panel; even an empty, invalid form goes there first. Cancel returns to Settings with the slide-over closed and the invitees typed lost.
- **Severity:** minor
- **Suspected cause (Halogen):** The action endpoint redirects through the password.confirm flow (303 from /admin/forge/website/settings/actions/invite-staff) instead of the modal confirming in place; packages/react/src/components/actions/action-modal.tsx submits through store.submit and follows the redirect.
- **Fix in:** P51 (not placed in P68)

### UX-017: Time pickers in one form show 24-hour '18:00' and 12-hour '06 : 00 PM' side by side

- **Area:** Forms and fields, DateTimePicker / DateRangePicker / TimePicker (time part)
- **Where:**
  - /admin/forge/meetups/6/edit — When (Starts at 18:00, Ends at 21:00) vs Registration closes at (06 : 00 PM)
  - /admin/forge/meetups/6/edit — Agenda › Starts at (18:00 …)
  - /admin/forge/posts/create — Published at (05 : 16 PM)
- **Steps:** 1. Open /admin/forge/meetups/6/edit as admin (English). 2. Compare the When times with Registration closes at.
- **Seen at:** 1440 px; light, dark; Chromium
- **Screenshots:** `forms-meet-when-edit-1440-light-a.png`, `forms-focus-timeselect-1440-light-a.png`
- **Expected:** All times of a form follow the formatting locale's hour cycle (en-US: 6:00 PM, or the panel's 24-hour choice everywhere).
- **Actual:** A time with minutes_step/hours_step is a Select whose options are labelled '18:00' (24-hour), while a time without a step is ui-sdk's TimeInput which follows the locale ('06 : 00 PM'). The same meetup shows both clocks two rows apart.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/fields/date-time-picker.tsx:309 — stepped times are labelled `time.slice(0, 5)` instead of being formatted with the formatting locale (e.g. Intl.DateTimeFormat hour/minute), while the TimeInput branch (line 342) receives `locale`.
- **UI SDK:** Short of UI SDK's Time Input: "The input shows the locale's clock. Set hourCycle to 12 or 24 to choose one" (docs/components/time-input.md:69). The stepped Select branch writes its own 24-hour labels instead of the clock the TimeInput branch shows.
- **Fix in:** T68.1

### UX-018: Date-range filter's two date boxes have no visible From/Until label or placeholder, and only the first has a calendar button

- **Area:** Lists and tables, DateFilter (range)
- **Where:**
  - /admin/forge/comments — Filters › Received
  - /admin/forge/subscribers — Add filter › Subscribed (same component)
- **Steps:** 1. Open /admin/forge/comments, Filters. 2. Look at 'Received'.
- **Seen at:** 1440, 390 px; light, dark; Chromium, WebKit
- **Screenshots:** `lists-comments-datefilter-light-chromium.png`, `lists-comments-datefilter-dark-webkit.png`
- **Expected:** Each end is identifiable without a screen reader: a visible 'From' / 'Until' label or placeholder (Filament's date filter shows 'Created from' / 'Created until' labels) and a picker on each, or one range field showing 'From – Until'.
- **Actual:** Two identical empty boxes under 'Received'; 'From' and 'Until' exist only as aria-labels. The second box has no calendar button, so it looks like a different kind of field. The time boxes beside them show greyed '— : — —' until a date is set, with no hint why.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/filters/date-filter.tsx:101-125 — DatePickerInput gets aria-label={label} only, and the DatePickerTrigger renders for !isEnd only. (The calendar grid itself is K1.)
- **UI SDK:** Short of UI SDK's range example, which gives each end its own name and placeholder (`<DatePickerInput aria-label="Check in" placeholder="Check in" />`, `<DatePickerInput end … placeholder="Check out" />`, docs/components/date-picker.md:222-224).
- **Fix in:** T68.1

### UX-019: Rich editor's sticky toolbar and the form's sticky table of contents stick at the same top and overlap

- **Area:** Forms and fields, RichEditor sticky toolbar + Form table_of_contents
- **Where:**
  - /admin/forge/posts/58/edit — Content editor, scrolled
  - /admin/forge/posts/create — Content editor, scrolled
- **Steps:** 1. Open a post's edit page. 2. Scroll so the Content editor's toolbar reaches the top bar.
- **Seen at:** 1440, 1024, 390 px; light, dark; Chromium
- **Screenshots:** `forms-sticky-toolbar-toc-1440-light-a.png`, `forms-sticky-toolbar-toc-390-light-c.png`, `forms-sticky-toolbar-toc-1024-dark-b.png`
- **Expected:** Only one band sticks under the top bar at a time, or the editor toolbar sticks below the table of contents (its top offset adds the TOC's height), so the TOC links stay readable and usable.
- **Actual:** Both are `sticky top-topbar z-sticky`. The editor toolbar (top 63–100 px) covers the TOC nav (56–92 px): only 'Con' of 'Content' shows, 'Publishing' and 'Search engines' are hidden under the toolbar, and the stuck toolbar floats without the editor's border (its box no longer frames the content under it).
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/fields/rich-editor/toolbar.tsx:160 (`sticky top-topbar z-sticky`) and packages/react/src/components/layouts/table-of-contents.tsx:22 (`sticky top-topbar z-sticky`) use the same offset and layer.
- **Fix in:** T68.6

### UX-020: A single-file upload that holds a file offers no way to replace it, and its label points at nothing (profile Portrait)

- **Area:** Auth and account, FileUpload (single, avatar)
- **Where:**
  - /admin/forge/profile › About you › Portrait (admin, author — any user with a portrait)
- **Steps:** 1. Open /admin/forge/profile as the admin. 2. Look for a way to choose a new portrait; click the 'Portrait' label.
- **Seen at:** 1440, 390 px; light; Chromium
- **Screenshots:** `shell-profile-portrait-1440-light.png`
- **Expected:** Filament's avatar() upload is a circular FilePond whose click or drop replaces the image; a single-file field keeps a 'Replace'/drop target, and its label focuses the control.
- **Actual:** The field shows the round image and a bare × below it. No drop zone, no file input (document has no input[type=file]), and <label for="avatar"> targets no element, so clicking 'Portrait' does nothing. To change a portrait the user must guess to remove it first, then a drop zone appears.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/fields/file-upload.tsx:104 sets `room = 1 - taken` for a single file, and :194 renders the drop zone (which holds the input the label targets) only when room > 0.
- **Fix in:** T68.4

### UX-021: New token modal has no Cancel button and its required Name has no required mark

- **Area:** Auth and account, AI access › New token dialog
- **Where:**
  - /admin/forge/profile › AI access › Personal access tokens › New token
- **Steps:** 1. Open /admin/forge/profile as the admin. 2. Click New token. 3. Look at the footer and the Name label.
- **Seen at:** 1440, 390 px; light, dark; Chromium
- **Screenshots:** `shell-profile-newtoken-admin-1440-light.png`, `shell-profile-newtoken-admin-390-dark.png`
- **Expected:** A footer with Cancel beside the primary button, as shadcn's dialog demo (DialogClose 'Cancel' + Save, references/ui/apps/v4/content/docs/components/dialog.mdx) and every Halogen action modal (action-modal.tsx:483-541) have; required fields marked with '*' like the panel's other forms (profile Name*, Email*).
- **Actual:** Footer holds only 'Create token' (the only way out is the small × or Esc). Name is `required` but its label shows no asterisk, so an empty submit is the first hint.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/ai-access.tsx:502-504 DialogFooter renders only the SubmitButton; :409-417 FieldLabel for the required Input has no required indicator.
- **Fix in:** T68.7

### UX-022: Profile: AI access is a card inside a card, and it sits between the profile's fields and their Save button

- **Area:** Auth and account, FormRenderer page cards / AiAccess
- **Where:**
  - /admin/forge/profile — AI access section (admin; every user with AI access)
- **Steps:** 1. Open /admin/forge/profile. 2. Scroll past About you.
- **Seen at:** 1440, 1024, 768, 390 px; light, dark; Chromium
- **Screenshots:** `shell-profile-ai-light.png`, `shell-profile-full-admin-1440-light.png`
- **Expected:** One card like Account and About you, and the Save button right after the fields it saves (AI tokens are created and revoked on their own, not by Save).
- **Actual:** The AI access block has two nested section-card borders (outer card + inner card with its own padding), so its content is indented ~22 px more than the other sections; 'Save changes' comes after it, far from Account/About you, so it reads as if it saved the tokens. Inside, 'Personal access tokens' has a gap under its title while 'Connected clients' has none.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/form-renderer.tsx:396-412 wraps an unframed top-level component in `section-card` (pageCards from @halogenhq/core does not count AiAccess as framed) while components/ai-access.tsx:90-93 draws its own <Section> card; ai-access.tsx:148-150 vs :222-226 give the two sub-headings different spacing. Placement: examples/demo/src/admin/profile.rs:69 puts AiAccess::new() inside the saved form.
- **Fix in:** T68.4

### UX-023: Sign-up shows only the password's error on an empty submit, in English in the Vietnamese portal

- **Area:** Auth and account, Registration (portal sign-up)
- **Where:**
  - /write/register — submit the empty form
- **Steps:** 1. In a fresh context open /write/register. 2. Click 'Tạo tài khoản' without filling anything.
- **Seen at:** 1440, 390 px; light, dark; Chromium
- **Screenshots:** `shell-portal-register-errors-390-dark-chromium.png`
- **Expected:** Every invalid field flagged at once (Họ và tên, Địa chỉ email, Mật khẩu), in the portal's language, as the panel login does for both its fields.
- **Actual:** Only 'Mật khẩu' turns red, with 'The password field is required.' in English; the empty required name and email show nothing until the password passes and the form is sent again. (The form is novalidate, so the browser doesn't catch them either.)
- **Severity:** minor
- **Suspected cause (Halogen):** crates/halogen/src/http/handlers/registrations.rs:83-85 validates NewPassword first and returns its errors before `validate(&form::<P>(&panel), input)` runs on the other fields; the message comes from the validator's English catalog, which the portal's vi catalog (examples/demo/resources/lang/) doesn't cover.
- **Fix in:** T68.7

### UX-024: Calendar ignores the panel locale and lets one long title stretch a whole week row

- **Area:** Dashboards, widgets and custom pages, CalendarPage (The Forge host page)
- **Where:**
  - /admin/forge/calendar — month grid and phone list
- **Steps:** 1. Open the Calendar as a Vietnamese persona (moderator). 2. Compare with a venue View. 3. Look at a day with a long event title.
- **Seen at:** 1440, 390 px; light, dark; Chromium
- **Screenshots:** `records-vi-moderator-calendar-1440-a.png`, `records-vi-moderator-venues_1-1440-a.png`, `records-sw-chromium-calendar-1440-light.png`
- **Expected:** Dates and times follow the panel's locale as the rest of the panel does (venue View shows "18:00 16 thg 12, 2026"); today is marked in the grid; an event title is clamped to a few lines so a week row keeps its height; event links look like links.
- **Actual:** Weekdays, month and times are the browser's English ("Mon", "December 2026", "9:00 AM") for a Vietnamese user; a UIAudit post with a long headline grows the Dec 7 week to ~430 px; today (Dec 10) is not marked; event titles are links with no underline until hover.
- **Severity:** minor
- **Suspected cause (Forge):** examples/demo/resources/js/halogen/pages/calendar.tsx:236-257 call toLocaleDateString(undefined, ..) (browser locale) and formatDate without the panel locale (:213), :146-182 has no today state nor clamp, :226-228 link is `hover:underline` only.
- **Fix in:** T68.8

### UX-025: A flat (nested) section has no space between its header and its fields, nor above its footer actions

- **Area:** Forms and fields, Section (data-variant=flat, inside Tabs or another card)
- **Where:**
  - /admin/forge/staff/2/edit — Security tab › Password (description touches the 'Password' label; Save button touches Confirm password)
  - /admin/forge/staff/2/edit — Security › API access, Multi-factor authentication
  - any Section nested in a card or tab panel
- **Steps:** 1. Open /admin/forge/staff/2/edit. 2. Open the Security tab.
- **Seen at:** 1440, 390 px; light, dark; Chromium
- **Screenshots:** `forms-staff-password-section-390-dark-b.png`, `forms-staff-security-1440-light-a.png`
- **Expected:** The section's header (title + description) is separated from its first field by the same gap as in a carded section, and footer actions sit a field gap below the last control (Filament's nested sections keep the header/content gap).
- **Actual:** Measured gap 0 px between each section description and the next field label ('Leave it blank to keep the current one.' → 'Password', API access → 'API token', MFA → 'Second factor'), and 0 px between the Confirm password input and the section's Save button, so the description reads as part of the label and the button is glued to the input.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/core/css/patterns/section.css:25-30 — the flat variant sets --section-inset: 0px, and the header (padding-bottom 0) and body (padding = inset) rely on that inset for their separation; packages/react/src/components/fields/section.tsx:107 gives the footer `pb-(--section-inset)` and no top gap. The flat variant needs its own header/body and footer gap.
- **Fix in:** T68.4

### UX-026: A slug derived from a Vietnamese name keeps its diacritics and then fails the slug's own format rule

- **Area:** Forms and fields, TextInput derive_from(Derive::Slug) + regex (category slug)
- **Where:**
  - /admin/forge/categories › New category — Name 'UIAudit Ngôn ngữ lập trình' → Slug
- **Steps:** 1. Open /admin/forge/categories › New category. 2. Type a Vietnamese name, e.g. 'Ngôn ngữ lập trình'. 3. Tab through Slug.
- **Seen at:** 1440, 390 px; light, dark; Chromium
- **Screenshots:** `forms-cat-vi-slug-390-dark.png`, `forms-cat-vi-slug-1440-light.png`
- **Expected:** The slug the form writes for the editor is one the form accepts: 'ngon-ngu-lap-trinh' (transliterated, as Laravel's Str::slug does for Latin scripts), or the rule allows what derive writes. The Forge is a Vietnamese-and-English magazine, so this is the common case for its editors.
- **Actual:** Slug follows the name as 'uiaudit-ngôn-ngữ-lập-trình', live validation answers 422 'The slug field format is invalid.', and 'Generate from name' only regenerates the same invalid value; the editor must hand-type an ASCII slug.
- **Severity:** minor
- **Suspected cause (Forge, with a Halogen gap):** Mismatch between packages/core/src/derive.ts:55-73 (slug keeps letters of any script, matching laravel-rust Str::slug) and Forge's examples/demo/src/admin/resources/categories.rs:46 `.regex("^[a-z0-9]+(?:-[a-z0-9]+)*$")`. Either Forge's rule should accept Unicode letters (\p{Ll}) or Halogen should offer an ASCII-transliterating derivation; same pattern on any Forge slug with this regex.
- **Fix in:** T68.7

### UX-027: An upload rejected for its dimensions names the field 'file' instead of its label

- **Area:** Forms and fields, FileUpload (image_dimensions / image_aspect_ratio)
- **Where:**
  - /admin/forge/posts/create — Cover (min width 640, 16:9)
  - any FileUpload with image_dimensions or image_aspect_ratio, checked at upload
- **Steps:** 1. Open /admin/forge/posts/create. 2. Drop a 300×200 PNG on Cover.
- **Seen at:** 1440, 390 px; light, dark; Chromium
- **Screenshots:** `forms-cover-small-1440-light-a.png`, `forms-cover-small-390-dark-b.png`
- **Expected:** 'The cover field must be at least 640 pixels wide.' — the same label the save's check uses (file_upload.rs Problem::add formats with the field's name).
- **Actual:** 'The file field must be at least 640 pixels wide.' — the upload request's input name leaks into the message.
- **Severity:** minor
- **Suspected cause (Halogen):** crates/halogen/src/form/fields/file_upload.rs:411 — ImageShape::validate rejects with Problem::message()'s ':attribute', which on the upload endpoint resolves to the request input 'file'; Problem::add (line 351) used at save time formats the field's label instead.
- **Fix in:** T68.4

### UX-028: Create page heading title-cases the model label in every locale ('Tạo Bài Viết')

- **Area:** Forms and fields, Resources/Create page heading
- **Where:**
  - /write/forge/drafts/create as contributor (vi) — 'Tạo Bài Viết'
  - relation-manager create forms use the same label (relation-manager-form.tsx:73, untransformed — inconsistent)
- **Steps:** 1. Sign in as the Vietnamese contributor. 2. /write/forge/drafts › Thêm bài viết.
- **Seen at:** 1440, 390 px; light, dark; Chromium, WebKit
- **Screenshots:** `forms-portal-errors-full-1440-light-chromium-a.png`, `forms-portal-errors-full-390-dark-webkit-b.png`
- **Expected:** 'Tạo bài viết' — Vietnamese (like French, Spanish, etc.) writes headings in sentence case; Forge declares model_label = "bài viết". Filament title-cases only through `hasTitleCaseModelLabel`, which a resource can turn off.
- **Actual:** Every word of the label is capitalised: 'Tạo Bài Viết', while the breadcrumb, nav ('Bài của tôi') and button ('Thêm bài viết') are sentence case.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/pages/Resources/Create.tsx:23-25 — `resource.modelLabel.replace(/(^|\s)\S/g, toUpperCase)` unconditionally, regardless of locale, with no resource opt-out (no title-case setting in crates/halogen/src/resource.rs).
- **Fix in:** T68.7

### UX-029: Date, time, editor, date-filter, sub-navigation and table-of-contents controls draw a thin 1 px focus ring, unlike the 3 px halo of every other control, and the date input has no invalid ring

- **Area:** Forms and fields, DateTimePicker, TimeInput, editors, DateFilter, SubNavigation, TableOfContents
- **Where:**
  - /admin/forge/meetups/6/edit — Starts at / Ends at / Registration closes at dates and the registration time
  - /admin/forge/posts/58/edit — Expires on, Published at
  - /admin/forge/issues/*/edit — Send at
  - /admin/forge/meetups/6/edit — Starts at / Ends at / Registration closes at date inputs vs Capacity text input on the same form
  - /admin/forge — dashboard 'Days' From/To vs Section
  - /admin/forge/posts/58/edit — Content rich editor; record sub-navigation links (View/Edit/Comments…)
  - date filter in list filters; code and markdown editors
  - /admin/forge/posts/create — the form's table of contents (Content / Publishing / Search engines): a third style, a 2 px outline with offset
- **Steps:** 1. Tab through /admin/forge/meetups/6/edit. 2. Compare the ring on Title or Level with the ring on the Starts at date. 3. Submit /admin/forge/meetups/create empty and compare the time selects' red halo with the date inputs.
- **Seen at:** 1440, 390 px; light, dark; Chromium
- **Screenshots:** `forms-focus-compare-1440-light.png`, `forms-focus-daterange-1440-dark-b.png`, `forms-focus-timeselect-1440-light-a.png`, `forms-meet-when-errors-1440-light-a.png`, `cross-focusring-compare-light.png`, `cross-focusring-capacity-light.png`, `cross-focusring-date-light.png`
- **Expected:** The same focus ring as shadcn's Input/SelectTrigger (references/ui apps/v4/registry/bases/*/ui/input.tsx: focus-visible:ring-3 ring-ring/50, aria-invalid:ring-3 ring-destructive/20), which Halogen's text inputs, selects and the time Select use.
- **Actual:** Date inputs and the time segments draw `ring-1 ring-ring` (a 1 px solid line, box-shadow 0 0 0 1px) while text inputs and selects draw a 3 px translucent halo; when invalid, the time Select gets a red halo but the date input beside it only a red border.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/fields/date-time-picker.tsx:255-256 — the INPUT class string uses `focus-visible:ring-1 focus-visible:ring-ring` and `aria-invalid:border-danger` only (no ring-3/50, no aria-invalid ring), and TimeControl's TimeInput (line 359) adds `focus-within:ring-1`.
- **UI SDK:** Not a departure in behaviour; the skill's colour rule applies to whatever ring is drawn: "Control edges, focus indicators and state fills need 3:1 (WCAG 1.4.11)" (references/styles.md). The 1 px ring is Halogen's class string, not the registry's.
- **Fix in:** T68.1

### UX-030: Grid file previews are 40 px strips instead of square thumbnails

- **Area:** Forms and fields, FileUpload panel_layout(Grid)
- **Where:**
  - /admin/forge/venues/1/edit — Photos (and every venue's photos)
- **Steps:** 1. Open /admin/forge/venues/1/edit. 2. Look at the Photos grid.
- **Seen at:** 1440, 1024, 390 px; light, dark; Chromium
- **Screenshots:** `forms-venue-photos-1440-light-a.png`, `forms-venue-photos-390-dark.png`
- **Expected:** Square image tiles (the code asks for `aspect-square w-full`), as Filament's grid panel layout shows each image as a tile.
- **Actual:** Each image is the tile's full width but only 40 px tall (157×40 at 1024, 146×40 at 390), so the gallery shows thin cropped bands of the photos.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/fields/file-upload.tsx:553 with :609 — Thumbnail's base class `size-10` keeps h-10 after cn merges `w-full`, and a fixed height defeats `aspect-square`; the pending tile (line 592) adds `h-auto`, the uploaded tile doesn't.
- **Fix in:** T68.4

### UX-031: Grouped ToggleButtons wrap onto a second row with the leading border and corners missing

- **Area:** Forms and fields, ToggleButtons (grouped)
- **Where:**
  - /admin/forge/posts/58/edit — Content › Stage (1440, 1024: two rows Pitch|Draft / In review|Ready)
  - /admin/forge/posts/create — Stage at 390 ('Ready' wraps)
- **Steps:** 1. Open a post's edit page at 1440 (Stage sits in a half-width grid column) or the create page at 390. 2. Look at the Stage buttons.
- **Seen at:** 1440, 1024, 390 px; light, dark; Chromium
- **Screenshots:** `forms-stage-wrap-1440-light.png`, `forms-stage-wrap-390-light.png`, `forms-stage-wrap-1440-dark.png`
- **Expected:** A grouped (fused) toggle group is one row of joined buttons, as shadcn's ToggleGroup with spacing={0} (references/ui apps/v4/registry/bases/*/ui/toggle-group.tsx); when it can't fit it should switch to separate buttons (spacing) or stack vertically, never break the fused border.
- **Actual:** The fused group wraps: the first button of the second row has no start border and square leading corners (In review / Ready), the last button of the first row has no end border or end radius (Draft), so the control looks torn in two.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/fields/toggle-buttons.tsx:72 — `flex-wrap` is added to every ToggleGroup, including spacing 0 (grouped), whose item classes (components/ui/toggle-group.tsx:75: border-s-0 except :first, rounded-s-lg on :first, rounded-e-lg on :last) assume a single row. Distinct from K3 (amenities' pressed/unpressed borders).
- **UI SDK:** Not a departure: UI SDK's Toggle Group has no wrapping behaviour; the joined borders are the registry wrapper's `spacing={0}` classes, which assume one row.
- **Fix in:** T68.2

### UX-032: Postal code has no autocomplete token, so Safari's contact AutoFill guesses; and Thai postcodes are rejected

- **Area:** Forms and fields, TextInput (The Forge's venue form)
- **Where:**
  - /admin/forge/venues/1/edit and /create — Postal code
- **Steps:** 1. Open a venue's form. 2. Inspect the postal code input: no `autocomplete`. 3. Enter 10110 (a Bangkok postcode), Bangkok, TH and submit.
- **Seen at:** 1440 px; light; Chromium (attributes; Safari's AutoFill button itself doesn't render in Playwright WebKit)
- **Screenshots:** `lead-forge-postal-th.png`
- **Expected:** `autocomplete="postal-code"` on the postal code (the city already has `address-level2`), so Safari's contact AutoFill button, the person-circle-and-chevron icon the maintainer saw, offers the right card field; a length rule that accepts every country the form allows (VN and SG are 6 digits, TH is 5).
- **Actual:** The person-circle icon is Safari's contact AutoFill button, not something Halogen draws (the DOM has no icon in the input); the city's token is right, the postal code has none and Safari classifies it by its name. `length(6)` rejects Thai postcodes although the form offers TH and suggests Bangkok: "The postal code field must be at least 6 characters."
- **Severity:** minor
- **Suspected cause (Forge):** examples/demo/src/admin/resources/venues.rs:47 — `TextInput::new(Venue::postal_code).integer().length(6)` lacks `.autocomplete(Autocomplete::PostalCode)` and should allow 5–6 digits (`min_length(5).max_length(6)`).
- **Fix in:** T68.8

### UX-033: Required mark on radio, toggle-button and other legend-labelled fields is in the text colour, not red

- **Area:** Forms and fields, FieldHeading (legend variant) — Radio, ToggleButtons, CheckboxList
- **Where:**
  - /admin/forge/issues/6/edit — Schedule › Track opens*, Status*
  - /admin/forge/issues/5/edit — same (dark)
  - /admin/forge/profile › About you › Language*
  - Any required Radio / CheckboxList / ToggleButtons whose heading is a legend
- **Steps:** 1. Open /admin/forge/issues/6/edit, go to Schedule. 2. Compare the asterisks of Track opens / Status with Send at or any text input's.
- **Seen at:** 1440 px; light, dark; Chromium
- **Screenshots:** `forms-issue-track-opens-1440-light.png`, `forms-issue-status-radio-1440-light.png`, `forms-required-mark-legend-1440-dark.png`, `shell-profile-language-light.png`, `shell-profile-full-admin-1440-light.png`
- **Expected:** One required mark everywhere: the red (danger-text) asterisk that RequiredMark draws for labelled fields (e.g. 'Send at*', 'Title*').
- **Actual:** Legend-labelled fields draw a plain asterisk in the foreground colour (computed rgb(239,240,243) in dark vs rgb(248,153,150) for 'Send at'), so the required mark looks different on radios, toggle buttons and checkbox lists.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/fields/field-label.tsx:91-92 — the legend branch renders `<span aria-hidden="true">{ASTERISK}</span>` without RequiredMark's `text-sm leading-none font-medium text-danger-text` classes (line 157).
- **Fix in:** T68.2

### UX-034: Rich editor link popover: URL input has no visible label or placeholder and doesn't take the focus

- **Area:** Forms and fields, RichEditor › LinkPopover
- **Where:**
  - /admin/forge/posts/create — Content › Link
  - /admin/forge/posts/58/edit — Content › Link
  - Meetup description › Link
- **Steps:** 1. Type in Content, select text. 2. Press Link in the toolbar.
- **Seen at:** 1440 px; light; Chromium
- **Screenshots:** `forms-rich-link-1440-light-a.png`
- **Expected:** The popover shows what to type (a 'URL' label or an https:// placeholder) and moves focus to the input so the user can type the address at once, as Filament's link modal and shadcn's popover form examples do (references/ui apps/v4/content/docs/components/popover.mdx shows labelled inputs).
- **Actual:** An empty bare text box with only an Apply button; it has an aria-label (forms.fields.editor.link_url) but no visible label or placeholder, and the focus stays in the editor (document.activeElement is the ProseMirror DIV), so a keyboard user has to find the popover.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/fields/rich-editor/toolbar.tsx:572-590 — PopoverContent without initialFocus on the input; the Input has aria-label only, no placeholder/visible label.
- **UI SDK:** A departure from Popover's documented form pattern: "An ordinary form can save a value and then close the popover. Focus starts on the first field and returns to the trigger when the task finishes" (docs/components/popover.md:102). The link form neither takes the focus nor names its field visibly ("Name every control", SKILL.md).
- **Fix in:** T68.4

### UX-035: Column manager lists and reorders the record-title column as if it moved, but the table always keeps it first

- **Area:** Lists and tables, ColumnManager
- **Where:**
  - /admin/forge/posts — View › Columns (Title, the card title column)
- **Steps:** 1. Open /admin/forge/posts, View › Columns. 2. Note the list starts 'ID, Title, Slug…' while the table starts 'Title, ID, Slug…'. 3. Press 'Move Title down' twice, Apply.
- **Seen at:** 1440 px; light; Chromium
- **Screenshots:** `lists-posts-columns-light.png`, `lists-colmgr-title-moved.png`
- **Expected:** The manager shows the columns in the order the table shows them, marks a column that stays pinned as pinned, and disables moves that can't change the table (Filament's column manager lists the table's actual order).
- **Actual:** The manager's order is ID, Title, Slug, Stage; the table's is Title, ID, Slug, Stage. 'Pin Title' reads aria-pressed=false and its up/down arrows are enabled; after moving Title below Stage and applying, the table still shows title,id,slug,stage — the control silently does nothing.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/data-table.tsx:548 pins the record title column at the start (…layout.pinned, title) outside layout.pinned, while packages/react/src/components/column-manager.tsx:160-162 orders from orderedColumns(draft, names) (packages/core/src/table-layout.ts:66) which doesn't know about it.
- **UI SDK:** Not a UI SDK component: the column manager's order and pinning are Halogen's.
- **Fix in:** T68.5

### UX-036: Inline row action button group: the last button keeps a square end corner

- **Area:** Lists and tables, ActionButtonGroup (row actions with buttonGroup)
- **Where:**
  - /admin/forge/comments — Approve / Mark as spam in every row (table and cards)
- **Steps:** 1. Open /admin/forge/comments at 1440. 2. Look at the joined Approve and Mark as spam buttons at the start of a row.
- **Seen at:** 1440, 1024, 390 px; light, dark; Chromium
- **Screenshots:** `lists-comments-row-light.png`, `lists-comments-buttongroup-light.png`, `lists-comments-buttongroup-dark.png`
- **Expected:** A ButtonGroup rounds its first button's start and its last button's end (shadcn button-group). The pair should read as one pill.
- **Actual:** Approve has radius 6px 0 0 6px, Mark as spam has radius 0 on both ends, so the group ends in a square corner; the rounding goes to the hidden tooltip <div data-slot="tooltip-content"> after it. Computed: children = BUTTON Approve, DIV tooltip-content, BUTTON Mark as spam (r=0px), DIV tooltip-content (r=0 6px 6px 0).
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/actions/action-trigger.tsx:246-248 renders <TooltipContent> next to the trigger, inside the ButtonGroup (packages/react/src/components/actions/action-group-menu.tsx:80). ui/button-group.tsx's :not(:has(~[data-slot])) rules count the tooltip-content divs as the group's last [data-slot] child. The tooltip content must render outside the group (portal) or carry the popover attribute the group's selectors skip.
- **UI SDK:** A departure from the same guidance: the TooltipContent renders in place inside the button group, so the registry's `:last-child` corner rule matches the tooltip instead of the last button. "A parent's rules for its children, like & > * or :first-child … also match open content that sits among those children" (docs/popups.md:7); "Tooltips render in place and show in the top layer" (docs/components/tooltip.md:595).
- **Fix in:** T68.5

### UX-037: On a phone, a card's 'time ago' tooltip trigger has a 16 px tall target because its hit area is clipped by the truncating cell

- **Area:** Lists and tables, DataTableCards (card layout) › TextColumn tooltip trigger
- **Where:**
  - /admin/forge/comments at 390 — 'Received 2 months ago' under each card's Status select (10 per page)
- **Steps:** 1. Open /admin/forge/comments at 390×844 (touch). 2. Run axe or tap just above/below '2 months ago'.
- **Seen at:** 390 px; light, dark; Chromium, WebKit
- **Screenshots:** `cross-target-comments-390.png`
- **Expected:** Targets reach 24×24 px or have 24 px spacing (WCAG 2.2 SC 2.5.8); Halogen's own rule (packages/react/src/css/app.css:21-37, tokens.css hit-area) grows small targets to 44 px on a coarse pointer.
- **Actual:** axe target-size (serious): 'Target has insufficient size (77.5px by 16px) … safe clickable space has a diameter of 20px'. elementFromPoint 8 px above/below the text hits the card, not the trigger: the 44 px ::after hit area is cut off.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/data-table-cards.tsx:184 — `<dd className="min-w-0 truncate">` sets overflow:hidden, which clips the trigger's `relative hit-area` ::after (packages/react/src/components/columns/text-column.tsx:154).
- **Fix in:** T68.5

### UX-038: Phone card meta pairs sit on different baselines when a value holds a swatch, icon or copy button

- **Area:** Lists and tables, DataTableCards (meta <dl>)
- **Where:**
  - /admin/forge/categories at 390 — 'Slug news' vs 'Accent ■ #1d4ed8' (8 px lower)
  - /admin/forge/meetups at 390 — 'Venue ⌖ The Forge Loft' vs 'Where ⌖' (4 px)
  - /admin/forge/tags at 390 — 'Handle #rust ⧉' vs 'Posts 20' (4 px)
- **Steps:** 1. Open /admin/forge/categories at 390. 2. Compare the 'Slug' and 'Accent' labels on one card.
- **Seen at:** 390, 768 (cards) px; light, dark; Chromium, WebKit
- **Screenshots:** `lists-card-meta-categories-light-chromium.png`, `lists-card-meta-categories-dark-webkit.png`
- **Expected:** Label/value pairs on one meta line share a baseline.
- **Actual:** Measured dt bottoms: categories Slug 278 / Accent 286; meetups Venue 344 / Where 348; tags Handle 282 / Posts 278 — the same in Chromium and WebKit.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/data-table-cards.tsx:180 — the <dl> is 'flex flex-wrap' with the default align-items: stretch, so each pair is top-aligned and only aligned to its own dd's baseline (line 182 items-baseline); a dd whose first child is an inline-flex swatch/icon/copy button has a lower baseline. items-baseline on the dl (and inline content in the cells) lines them up.
- **Fix in:** T68.5

### UX-039: Phone cards break emails and URLs at any character beside a badge, making cards tall and ragged

- **Area:** Lists and tables, DataTableCards (card title + badge)
- **Where:**
  - /admin/forge/subscribers at 390 — 'chau.nguyen@example.ne' / 't', 'giang.nguyen@example.n' / 'et'
  - /admin/forge/website/redirects at 390 — '/posts/webassembly-components-in-practice-first-look' over 6 lines (card 180 px tall) next to '301 Moved Permanently'; its 'Leads to' meta is cut off mid-word with no ellipsis or tooltip
- **Steps:** 1. Open /admin/forge/subscribers (or website/redirects) at 390×844. 2. Read the cards' titles.
- **Seen at:** 390 px; light, dark; Chromium, WebKit
- **Screenshots:** `lists-card-title-subscribers-390-dark.png`, `lists-card-title-redirects-light-webkit.png`
- **Expected:** A long title wraps at word/URL boundaries (break-words) or truncates with an ellipsis and its full text available; a wide badge drops under the title rather than squeezing it to a sliver. One stray letter on its own line shouldn't happen.
- **Actual:** The title uses wrap-anywhere in a flex-1 column beside a shrink-0 badge, so the email breaks before its last 1–2 letters and a redirect path becomes a 6-line, ~150 px column; the copy button floats at mid-height. The 'Leads to' value is clipped at the card edge without an ellipsis.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/data-table-cards.tsx:156-169 — title div 'min-w-0 flex-1 font-medium wrap-anywhere' beside badge 'ms-auto shrink-0' in a non-wrapping flex row; packages/react/src/components/data-table-cards.tsx:184 dd 'truncate' around a cell whose inner element doesn't inherit the ellipsis.
- **Fix in:** T68.5

### UX-040: Phone cards with several row actions squeeze the content into half the card

- **Area:** Lists and tables, DataTableCards (trailing actions column)
- **Where:**
  - /admin/forge/comments at 390 — expand chevron + Approve/Spam group + ⋯ take 150 px, the comment body wraps in 172 px of a 332 px card
  - /admin/forge/meetups at 390 — 'Add speakers' icon + badge + ⋯ narrow the title ('Masterclass: async / Rust internals')
  - /admin/forge/posts at 390 — badge + Publish icon + ⋯ (titles wrap over 2 lines)
- **Steps:** 1. Open /admin/forge/comments at 390×844. 2. Look at any card.
- **Seen at:** 390 px; light, dark; Chromium, WebKit
- **Screenshots:** `lists-comments-card-390-light-webkit.png`, `lists-comments-card-390-dark-chromium.png`
- **Expected:** The trailing actions sit on the card's first line only; the body, meta and the inline Status select use the card's full width below it, so a two-line comment stays two short lines (cf. shadcn Item / Card with CardAction in the header row).
- **Actual:** The trailing actions are a full-height sibling column of the content (flex items-start), so every content line (author, email, body, Status, Received) is limited to 172 px; the card grows to 152 px for one short comment and the body breaks after 'Sending it'.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/data-table-cards.tsx:94-117 — leading, content (flex-1) and trailing (shrink-0) are siblings of one row, so the trailing actions reserve their width down the whole card.
- **Fix in:** T68.5

### UX-041: Query builder's “or” group controls repeat at every level with near-identical labels

- **Area:** Lists and tables, QueryBuilder filter
- **Where:**
  - /admin/forge/subscribers — filters sidebar › Segment
- **Steps:** 1. Open /admin/forge/subscribers at 1440. 2. Segment › Add rule, then Add “or” groups.
- **Seen at:** 1440, 390 (in the View popover) px; light; Chromium
- **Screenshots:** `lists-subs-querybuilder.png`, `lists-subs-addrule-light-1440.png`
- **Expected:** One clear way to add an OR branch and remove it. Filament 6 offers 'Add rule' and 'Add OR' (references/filament-6.x/packages/query-builder/resources/lang/en/query-builder.php:557-563); a rule row's controls align on one line.
- **Actual:** After one 'Add “or” groups' the sidebar shows 'Add rule' + 'Add “or” groups' three times, plus 'Add “or” group' and 'Remove “or” groups', two loose × buttons at different heights, and an empty second branch with nothing but buttons. The plural/singular pair ('groups'/'group') is hard to tell apart. The Field and Condition selects don't fill the rule's width and the Value input below has no placeholder, leaving a ragged rule box.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/filters/query-builder.tsx:168, 226, 229 render the add/remove controls at each nesting level; labels in crates/halogen/resources/lang/en.json:812-816.
- **Fix in:** T68.5

### UX-042: Sort-level badge '2' shows with no level 1 when the default sort's first column has no sort button

- **Area:** Lists and tables, DataTable header (multi-sort index)
- **Where:**
  - /admin/forge/posts — 'Published at ↓ 2' on every tab (default sort stage, -published_at), visible once the table is empty or scrolled sideways
- **Steps:** 1. Open /admin/forge/posts?tab=needs_review (empty) or search 'zzzq'. 2. Read the header row.
- **Seen at:** 1440, 1024 px; light; Chromium
- **Screenshots:** `lists-posts-tab-empty-c.png`, `lists-posts-search-empty-light.png`
- **Expected:** A sort position appears only when the user can see every level, or the levels are numbered among the visible sortable headers; a single user-visible sort shows no number.
- **Actual:** Only 'Published at ↓ 2' is marked. Level 1 (stage) isn't a sortable column, so the header row shows a '2' with no '1' anywhere, which reads as a bug.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/data-table.tsx:1430-1438 — shows getSortIndex()+1 whenever sorting.length > 1, counting the default sort's levels on columns that have no sort button (Stage isn't sortable in examples/demo/src/admin/resources/posts.rs).
- **Fix in:** T68.5

### UX-043: Sortable column headers use a smaller font and sit 3 px off their column's cells

- **Area:** Lists and tables, DataTable header (sort button)
- **Where:**
  - /admin/forge/posts — Title, ID, Author, Published at, Created vs Slug, Stage, Category
  - /admin/forge/categories — Name, Posts vs Slug, Accent
  - /admin/forge/meetups, /admin/forge/media, /admin/forge/staff, /admin/forge/issues, /admin/forge/website/redirects, /admin/forge/subscribers — every sortable header
- **Steps:** 1. Open /admin/forge/categories at 1440. 2. Compare the 'Name' and 'Posts' headers with 'Slug' and 'Accent'.
- **Seen at:** 1440, 1024, 768 px; light, dark; Chromium
- **Screenshots:** `lists-vp-categories-1440-light-chromium.png`, `lists-vp-staff-1440-light-chromium.png`, `lists-vp-media-1440-light-chromium.png`
- **Expected:** Every header in one row shares one type size (text-sm, 14px), and its text lines up with its cells. shadcn's data table (references/ui apps/v4/examples/base/data-table-demo.tsx) uses a default-size ghost Button for a sortable header, so the header keeps text-sm.
- **Actual:** Sortable headers render 12.8px (Button size sm: text-[0.8rem]) beside 14px plain headers in the same row, and their label starts 3 px right of the cell text (-ms-2 = 8px against the sm button's px-2.5 = 10px). Measured on categories: Name hx 340 / cell 337, Slug hx 577 / cell 577.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/data-table.tsx:1423-1426 — the sort button is <Button variant="ghost" size="sm" className="-ms-2">; size sm in packages/react/src/components/ui/button.tsx:26 sets text-[0.8rem] and px-2.5, which -ms-2 doesn't cancel. Use the default size's text-sm (or text-sm on the button) and -ms-2.5 / -me-2.5.
- **Fix in:** T68.5

### UX-044: Striped rows use the hover colour, so a striped row shows no hover and stripes are barely visible

- **Area:** Lists and tables, DataTable (striped rows / row states)
- **Where:**
  - /admin/forge/subscribers — every other row (the only striped list in The Forge)
- **Steps:** 1. Open /admin/forge/subscribers. 2. Hover the 2nd row, then the 1st.
- **Seen at:** 1440, 1024 px; light, dark; Chromium
- **Screenshots:** `lists-subs-striped-hover-light.png`, `lists-subs-striped-hover-dark.png`
- **Expected:** Hover is visibly different from the stripe (Filament's striped table uses a lighter stripe and a separate hover tint), and the stripe itself reads as a stripe in both themes.
- **Actual:** Odd rows #f8f9fb, even rows #f2f4f6 (dark #0d0e11 / #121315 — a ~1.04:1 difference). Hovering an even row stays #f2f4f6 — no feedback; hovering an odd row turns it into exactly the stripe colour, so the hovered row looks like a stripe.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/data-table.tsx:1030 tints a striped row 'bg-inset', the same token packages/react/src/components/data-table.tsx:1742 (ROW_STATES 'hover:bg-inset') uses for hover; --inset is defined at packages/core/css/tokens.css:73/148.
- **Fix in:** T68.5

### UX-045: Toolbar actions render smaller than the search, Filters and View beside them

- **Area:** Lists and tables, DataTable toolbar (toolbar actions via ActionTrigger)
- **Where:**
  - /admin/forge/posts — 'Export' (28 px, radius 4.8 px) beside the search (32 px) and 'Filters' / 'View' (32 px, radius 6 px)
  - any list with a toolbar action (ExportAction, or a host's toolbar action)
- **Steps:** 1. Open /admin/forge/posts at 1440 or 1024. 2. Compare the Export button with Filters and View on the same row.
- **Seen at:** 1440, 1024, 768 px; light, dark; Chromium
- **Screenshots:** `lists-toolbar-heights-light-1440.png`, `lists-toolbar-heights-dark-1024.png`
- **Expected:** Controls on one toolbar row share one height and radius (shadcn's data-table toolbar uses h-8 for its input, filter buttons and view options alike).
- **Actual:** Measured: search 32, Export 28, Filters 32, View 32; Export also has a smaller radius and 0.8rem text, so the row looks uneven.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/actions/action-trigger.tsx:91 defaults a trigger's size to 'sm' (Button size sm: h-7, text-[0.8rem], packages/react/src/components/ui/button.tsx:26), and the toolbar renders toolbar actions with it, while FiltersTrigger and the View button (packages/react/src/components/data-table.tsx:1245-1258) use the default size.
- **Fix in:** T68.5

### UX-046: Validation messages stay English in a Vietnamese form, with the Vietnamese label lower-cased inside ('The tiêu đề field is required.')

- **Area:** Localization, Server validation messages
- **Where:**
  - /write/forge/drafts/create as contributor (vi) — Tiêu đề
  - every vi persona form (editor/moderator) — e.g. /admin/forge/categories modal as vi
- **Steps:** 1. As the Vietnamese contributor, open /write/forge/drafts/create. 2. Press Tạo with an empty title.
- **Seen at:** 1440, 390 px; light, dark; Chromium, WebKit
- **Screenshots:** `forms-portal-errors-full-1440-light-chromium-a.png`, `forms-portal-errors-full-390-dark-webkit-b.png`
- **Expected:** A Vietnamese message ('Vui lòng nhập tiêu đề.' / 'Trường tiêu đề là bắt buộc.'), as every other string on the page is Vietnamese.
- **Actual:** 'The tiêu đề field is required.' — the English rule message with the translated label lower-cased into it. Stage options 'Pitch'/'Draft' are also untranslated (Forge enum labels).
- **Severity:** minor
- **Suspected cause (laravel-rust and Halogen):** Rule messages come from laravel-rust's English validator messages, which have no locale catalog (laravel-rust 0.3.0 docs/validation.md 'Custom messages and labels' §1667 offers only per-rule overrides), and neither Halogen (crates/halogen/resources/lang has only en.json, no validation keys) nor Forge (examples/demo/resources/lang/halogen/vi.json) supplies Vietnamese ones. Upstream ask + Halogen catalog keys; Forge's Stage enum labels are Forge configuration.
- **Fix in:** P35 (not placed in P68)

### UX-047: [Simulated RTL] A phone number in a tel text input displays with its digit groups reversed

- **Area:** Localization, TextInputField (tel / url / email inputs)
- **Where:**
  - /admin/forge/venues/1/edit — Phone '+84 24 3826 0100' displays as '0100 3826 24 84+'
  - the same for any TextInput::tel(); email and URL values beginning with a Latin letter display correctly but align to the right
- **Steps:** FOUND UNDER A SIMULATED RTL DIRECTION (The Forge has no RTL locale): 1. Serve the panel with the catalog's layout.direction = rtl and <html dir=rtl> (rewritten in the responses). 2. Open /admin/forge/venues/1/edit. 3. Look at Phone.
- **Seen at:** 1440, 390 px; light, dark; Chromium
- **Screenshots:** `cross-rtl-tel-390-dark.png`, `cross-rtl-_admin_forge_venues_1_edit-1440-light.png`
- **Expected:** Phone numbers, URLs and email addresses are left-to-right data and keep their order in an RTL page: the input gets dir="ltr" (aligned to the inline end if desired), the usual practice for type tel/email/url fields in RTL UIs.
- **Actual:** The input inherits direction: rtl; the Unicode bidi algorithm reorders the space-separated digit groups and moves the leading '+' to the end: '0100 3826 24 84+'.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/fields/text-input.tsx:75-92 — the input's props set inputMode (tel/url/email) but no `dir`; TextInput::tel() is configured at examples/demo/src/admin/resources/venues.rs:69.
- **Fix in:** P35 (not placed in P68)

### UX-048: A nested resource's list subscribes to a channel that is always refused (403 on every visit)

- **Area:** Records, actions and modals, Live list channel of a nested resource (broadcasting auth)
- **Where:**
  - /admin/forge/meetups/6/agenda-items (any meetup's Agenda)
- **Steps:** 1. Open a meetup's Agenda page as admin. 2. Watch the console / network: POST /admin/forge/broadcasting/auth for channel "private-halogen.admin.forge.meetups;6;agenda-items" answers 403.
- **Seen at:** 1440, 1024, 768, 390 px; light, dark; Chromium
- **Screenshots:** `records-agenda-1440.png`
- **Expected:** The list's live channel is authorized for a user who may list the slots, so the Agenda reloads as slots change, with no console error.
- **Actual:** The channel is refused for the admin: "Failed to load resource: 403 (Forbidden)" in the console on every visit, and the Agenda never updates live. Top-level lists (meetups, posts) authorize fine.
- **Severity:** minor
- **Suspected cause (Halogen):** crates/halogen/src/broadcast.rs:268-283,343-348 — the list prop subscribes with resource.slug() of the nested resource under its parent ("meetups/6/agenda-items" → segment "meetups;6;agenda-items", http/handlers/resources.rs:110-114), but resource_channel_access only matches `find()` against the panel's registered resources' own slugs, so a nested list's channel falls through to `Ok(false)`.
- **Fix in:** P38 (not placed in P68)

### UX-049: Modal footers order and stack their buttons differently by kind of modal

- **Area:** Records, actions and modals, ActionModal / RelationManagerForm / AlertDialog footers
- **Where:**
  - /admin/forge/posts/58 — Publish, Change author (action modals): [Primary][Extra][Cancel]
  - /admin/forge/posts/58/tags — New → "Create tag" (relation manager form): [Cancel][Create & create another][Create]
  - /admin/forge/audience — Remove bounced readers (confirmation): [Cancel][Remove bounced readers]
  - /admin/forge/venues/1 — Schedule a meetup wizard: [Next][Cancel] left-aligned in the body with no footer band
  - 390: action modals keep an inline right-aligned row, the relation-manager form stacks full-width buttons with Create on top
- **Steps:** 1. On a post View open Publish, then Change author. 2. On the post's Tags page open New. 3. On Audience open "Remove bounced readers". 4. On a venue View open "Schedule a meetup". Compare the footers, at 1440 and at 390.
- **Seen at:** 1440, 390 px; light, dark; Chromium
- **Screenshots:** `records-modal-publish-chromium-1440-light-a.png`, `records-tags-new-errors-1440-light-a.png`, `records-schedule-wizard-chromium-1440-light-a.png`, `records-tags-new-errors-390-dark-b.png`, `records-modal-publish-chromium-390-dark-a.png`
- **Expected:** One footer convention for every modal: shadcn's DialogFooter/AlertDialogFooter put Cancel first and the primary action last (rightmost), stacking reversed on a phone (.claude/references/ui apps/v4/registry/bases/*/ui/dialog.tsx, docs components/dialog.mdx). A wizard's Next/Cancel sit in the same footer band.
- **Actual:** Action modals put the primary first and Cancel last; relation-manager create/edit modals and confirmations put Cancel first and the primary last; the wizard puts Next/Cancel left-aligned inside the body with no footer band. The same "Create"/"Cancel" pair therefore swaps places between modals, and at 390 one kind stacks while the other stays in a row.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/actions/action-modal.tsx:518-548 (items ordered submit, footer actions, cancel, rendered by a Toolbar in DialogFooter at :375) vs packages/react/src/components/relation-managers/relation-manager-form.tsx:168-180 (Cancel first) and action-modal.tsx:241-242 (AlertDialogFooter, Cancel first); the wizard's WizardActions at action-modal.tsx:579 render in the body.
- **Fix in:** T68.7

### UX-050: Venue infolist is declared in two columns but every entry spans the full width

- **Area:** Records, actions and modals, Infolist columns (The Forge configuration)
- **Where:**
  - /admin/forge/venues/1 (every venue View)
- **Steps:** 1. Open a venue View at 1440.
- **Seen at:** 1440, 1024 px; light, dark; Chromium
- **Screenshots:** `records-sw-chromium-venues_1-1440-light.png`, `records-vi-moderator-venues_1-1440-a.png`
- **Expected:** The README coverage map places `Infolist::columns` at "The venue, in two columns": City/Phone and the inline Address/Capacity side by side.
- **Actual:** One column at every width: Address, Capacity, City and Phone each take a full row (Capacity's value floats 1000 px away at the right edge), so `columns(2)` has no visible effect.
- **Severity:** minor
- **Suspected cause (Forge):** examples/demo/src/admin/resources/venues.rs:114-122 sets `.columns(2)` but gives no entry a span, and outer infolist entries span the full grid by default (docs/infolists/entry-basics.md:170; packages/react/src/components/infolist-renderer.tsx:78-100 `fallback="full"`). The Forge needs `column_span(1)` on the paired entries — or Halogen's default makes `columns(n)` a no-op, unlike Filament where entries take one column.
- **Fix in:** T68.8

### UX-051: A render hook's host element appears after first paint and pushes the whole edit page down 47 px (CLS ≈ 0.1)

- **Area:** Shell and navigation, RenderHook › HostComponent (custom element, Suspense fallback null) — The Forge's RedirectsNotice in PageHeaderHeadingAfter
- **Where:**
  - /admin/forge/posts/58/edit — 'Renamed posts keep their old /posts/ links.' notice in the page header
  - any page with a render hook whose host element/module loads lazily (Suspense fallback null)
- **Steps:** 1. Hard-load /admin/forge/posts/58/edit. 2. The form, sub-navigation and header actions paint, then the redirects notice is inserted under the heading and everything below moves down by 47 px. 3. PerformanceObserver('layout-shift') reports 0.087–0.108.
- **Seen at:** 1440 px; light; Chromium
- **Screenshots:** `cross-film-postedit-800.png`, `cross-film-postedit-1200.png`, `cross-film-postedit-2500.png`
- **Expected:** Content rendered through a render hook reserves its place or is ready with the page, so the page does not jump after first paint (CLS < 0.1 'good' per web.dev; the shell's own placeholders do this for fields).
- **Actual:** Layout shift of 0.108 (no throttle) and 0.087 (throttled) at ~0.6–1.3 s: the sub-navigation/form column moves from y=144 to y=191 and the header actions from y=88 to y=135; the user's click target moves.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/host-component.tsx:23-28 — HostComponent wraps HostElement in Suspense with `fallback = null`, and HostElement (host-element.tsx:24) suspends on `use(defineHalogenElement(name))` until the asset module (/vendor/redirects/redirects-notice.js) loads; RenderHook (render-hook.tsx:15) passes no fallback. Configured by The Forge at examples/demo/src/admin/plugins/redirects/mod.rs:73-79 (RenderHook::PageHeaderHeadingAfter).
- **Fix in:** T68.6

### UX-052: Global search groups are headed by the lowercase, untranslated plural model label ('posts', 'meetups')

- **Area:** Shell and navigation, GlobalSearchResults (command palette)
- **Where:**
  - Command palette › search 'rust' — groups 'posts' and 'meetups' (admin, English)
  - Same for the editor and moderator in Vietnamese: 'posts' while the sidebar is their language
- **Steps:** 1. Press ⌘K / Ctrl+K on /admin/forge. 2. Type 'rust'.
- **Seen at:** 1440, 390 px; light, dark; Chromium
- **Screenshots:** `shell-palette-rust-admin-1440-light-chromium.png`
- **Expected:** A heading like the resource's title-case plural, 'Posts' / 'Meetups' (the navigation label), as Filament shows it: its group header applies `capitalize` to getPluralModelLabel() (references/filament-6.x/packages/panels/resources/css/components/global-search.css:49), and the label comes from the request's catalog.
- **Actual:** The group heading reads 'posts' and 'meetups' in lower case, beside the sentence-case 'Pages'/'Help' headings and record titles.
- **Severity:** minor
- **Suspected cause (Halogen):** crates/halogen-macros/src/resource.rs:8251 sends `labels.plural_model_label` (lowercase by design for mid-sentence use, crates/halogen/src/resource.rs:1511) as the group label; packages/react/src/components/global-search-results.tsx:21 prints it as the CommandGroup heading without title-casing (navigation_label = plural.title() exists at resource.rs:1515).
- **Fix in:** T68.7

### UX-053: On a phone, the form's table of contents and the record sub-navigation keep mouse-sized targets (17 px and 36 px) where Halogen grows every target to 44 px

- **Area:** Shell and navigation, TableOfContents (form section links), SubNavigation (record pages)
- **Where:**
  - /admin/forge/posts/create and /admin/forge/posts/58/edit — 'Content / Publishing / Search engines': 53×17, 69×17, 103×17 px
  - /admin/forge/posts/58 (View/Edit/Comments/Tags/SEO preview), /admin/forge/meetups/6/edit (Agenda), /admin/forge/website/settings (Redirects/Settings/Check a link): 36 px tall
- **Steps:** 1. Open /admin/forge/posts/create at 390×844 with a touch (coarse) pointer. 2. Measure the links in the sticky 'Contents' bar and, on a record page, the sub-navigation links.
- **Seen at:** 390 px; light, dark; Chromium
- **Screenshots:** `cross-target-section-anchors-390.png`, `cross-target-subnav-390.png`
- **Expected:** Halogen's D45 rule: 'A coarse pointer grows every control and hit area to 44 px' (packages/core/css/tokens.css:11-13, 256-268; packages/react/src/css/app.css:40-63 lists tabs, menu items, sidebar links…). WCAG 2.5.8 needs at least 24 px or spacing; the 17 px links pass axe only on spacing.
- **Actual:** The TOC links are bare text links 17 px tall (no padding, no hit-area); the sub-navigation links are fixed `py-2` 36 px. Neither is in app.css's coarse-pointer list, so they stay mouse-sized on a phone, while the tabs right next to them (tabs-tab) grow to 44–50 px.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/layouts/table-of-contents.tsx:27-33 (anchor with no padding or hit-area) and packages/react/src/components/sub-navigation.tsx:42-48 (`px-3 py-2`, no pointer-coarse sizing); neither selector is covered by the coarse-pointer rule in packages/react/src/css/app.css:46-63.
- **Fix in:** T68.6

### UX-054: Pages outside the panels are unstyled HTML stubs; the 404 says 'Halogen demo' and never says Not found

- **Area:** Shell and navigation, Forge app.html, magazine login view
- **Where:**
  - /nope (404) — Times-serif 'Halogen demo' heading with 'Open the admin panel'; the tab title says 'Not Found · The Forge'
  - / — the same stub
  - /login — the magazine's login for writers, unstyled browser-default form, no dark mode
- **Steps:** 1. In a fresh context open /nope, then /login.
- **Seen at:** 1440, 1024, 768, 390 px; light, dark; Chromium
- **Screenshots:** `shell-sw-guest-chromium-_nope-768-light.png`, `shell-sw-guest-chromium-_login-1024-dark.png`
- **Expected:** A 404 that says the page doesn't exist (the server already sends the Inertia 'Error' component with status 404) in The Forge's look, and a writers' login in the magazine's look, since every contributor enters the portal through it (README:55).
- **Actual:** /nope renders only the server-side fallback of resources/views/app.html: an h1 'Halogen demo' (stale name) and a link, no message; the Inertia page never mounts because app.html loads no script. /login is raw HTML with default fonts and controls, white in dark mode.
- **Severity:** minor
- **Suspected cause (Forge):** examples/demo/resources/views/app.html (hard-coded 'Halogen demo' body, no client bundle for the site's Inertia pages) and the magazine login view under examples/demo/resources/views/ (src/http/handlers/auth.rs).
- **Fix in:** T68.8

### UX-055: Record sub-navigation on a phone scrolls sideways with no cue, hiding its last items

- **Area:** Shell and navigation, SubNavigation
- **Where:**
  - /admin/forge/posts/58 and its Comments, Tags, SEO preview pages at 390
- **Steps:** 1. Open a post View at 390. 2. Look at the View / Edit / Comments / Tags / SEO preview row.
- **Seen at:** 390 px; light, dark; Chromium
- **Screenshots:** `records-subnav-390-a.png`, `records-subnav-390-b.png`
- **Expected:** Every page of the record is discoverable on a phone: the row wraps, shows a fade/scroll affordance, or moves the rest into a menu (shadcn Tabs list on mobile; Filament collapses sub-navigation into a select below md).
- **Actual:** The list scrolls horizontally (scrollWidth 504 in 358 px) with no fade or indicator; "Tags" is cut at the edge and "SEO preview" is entirely off-screen.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/sub-navigation.tsx — the list is `flex gap-1 overflow-x-auto lg:flex-col` with no affordance below lg.
- **Fix in:** T68.6

### UX-056: Safari/WebKit CSP violation reports are rejected with 400, so the panel never logs them

- **Area:** Shell and navigation, POST {panel}/csp-reports (store_report)
- **Where:**
  - /admin/csp-reports, from any /admin page in WebKit (e.g. /admin/login, /admin/forge)
- **Steps:** 1. In WebKit open /admin/login. 2. Trigger any style-src violation (an inline <style> without the nonce). 3. Watch the report request.
- **Seen at:** any px; any; WebKit (Chromium batches through report-to and isn't affected)
- **Screenshots:** none
- **Expected:** 204 and a logged violation, as for Chromium's reports.
- **Actual:** WebKit POSTs Content-Type application/csp-report with a single Reporting-API object: {"type":"csp-violation","url":…,"body":{"documentURL":…,"effectiveDirective":"style-src-elem","blockedURL":"inline",…}}. The endpoint answers 400 and the console shows 'Failed to load resource: 400 (Bad Request)' after every violation, so Safari users' violations are lost.
- **Severity:** minor
- **Suspected cause (Halogen):** crates/halogen/src/csp.rs:350-359 `violations` accepts only a JSON array of reports or an object with a `csp-report` key; a lone object with `type: "csp-violation"` and `body` falls through to `None` and store_report (:298) aborts 400.
- **Fix in:** P46 (not placed in P68)

### UX-057: Sheets' close button is named 'Close' in English whatever the panel's language

- **Area:** Shell and navigation, SheetContent (registry close button)
- **Where:**
  - Notifications drawer (bell) — editor and moderator in Vietnamese
  - Filters bottom sheet below sm (filters-popup.tsx:106)
  - Slide-over action modals (action-modal.tsx:338)
  - Relation manager slide-over forms (relation-manager-form.tsx:100)
- **Steps:** 1. Log in as the editor or the moderator (Vietnamese). 2. Click the bell (Thông báo). 3. Read the accessible name of the X button in the drawer (screen reader / accessibility tree).
- **Seen at:** 1440, 390 px; light, dark; Chromium
- **Screenshots:** `shell-notif-editor-390-dark.png`
- **Expected:** 'Đóng' — the panel's `layout.close` string, as ResponsiveDialogContent (components/patterns/responsive-dialog.tsx:22-31) and the sidebar sheet (app-sidebar.tsx:174-190) already do by replacing the registry's button.
- **Actual:** The X button's name is 'Close' (registry's hard-coded sr-only text) in every SheetContent that keeps the default close button; the drawer's title and empty state are Vietnamese around it.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/ui/sheet.tsx:80 hard-codes `<span className="sr-only">Close</span>`; database-notifications-trigger.tsx:70, filters/filters-popup.tsx:106, actions/action-modal.tsx:338 and relation-managers/relation-manager-form.tsx:100 render SheetContent with showCloseButton left on, unlike responsive-dialog.tsx which swaps in a translated close.
- **UI SDK:** The registry's English sr-only "Close" in sheet.tsx; the skill's rule is "Name every control" (SKILL.md), in the panel's language.
- **Fix in:** T68.6

### UX-058: Sidebar badges sit 6 px above their item's centre on a touch screen

- **Area:** Shell and navigation, SidebarMenuBadge
- **Where:**
  - Mobile sheet sidebar — Comments (40), Calendar (1)
  - Any sidebar item with a badge on a coarse pointer (tablet in landscape keeps the docked sidebar with 44 px rows too)
- **Steps:** 1. Open /admin/forge/posts at 390 px (touch). 2. Open the sidebar sheet. 3. Compare the Comments badge with its label.
- **Seen at:** 390 px; light, dark; Chromium, WebKit
- **Screenshots:** `shell-badge-390-chromium.png`, `shell-m-sheet-390-light.png`, `shell-wk-sheet-390.png`
- **Expected:** The badge vertically centred on its 44 px row, as it is on the 32 px rows with a mouse (badge centre = row centre at 768/1440).
- **Actual:** Rows grow to 44 px but the badge keeps `top-1.5`, so its centre is at row centre − 6 px (measured 428 vs 434 and 664 vs 670 in both engines); the badge floats near the top of the row.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/css/app.css:46-62 raises `[data-sidebar=menu-button]` to `min-height: var(--control-h)` (44 px) on a coarse pointer, while components/ui/sidebar.tsx:597 positions SidebarMenuBadge with fixed `peer-data-[size=default]/menu-button:top-1.5`; the coarse-pointer rule needs a matching badge offset (or centre it with top-1/2 -translate-y-1/2).
- **Fix in:** T68.6

### UX-059: Tenant and user avatars are rounded squares with a circular border ring drawn over them

- **Area:** Shell and navigation, TenantMenu / NavUser avatar
- **Where:**
  - Sidebar header — tenant menu trigger (The Forge logo), expanded and collapsed
  - Tenant popover — other tenants' initials (TA for The Anvil)
  - Top bar user menu avatar (admin, author, viewer images; BL initials in /write)
  - Mobile sheet sidebar — tenant trigger
- **Steps:** 1. Log in as admin, open /admin/forge. 2. Zoom on the tenant avatar at the top of the sidebar, then open the tenant menu and zoom on 'TA'.
- **Seen at:** 1440, 768, 390 px; light, dark; Chromium, WebKit
- **Screenshots:** `shell-tenant-avatar-light.png`, `shell-tenant-fallback-dark.png`, `shell-collapsed-header.png`
- **Expected:** One shape: shadcn's sidebar-07 nav-user/team-switcher draw a rounded-lg avatar whose fallback and border are rounded-lg too (references/ui/apps/v4/registry/bases/radix/blocks/sidebar-07/components/nav-user.tsx:45), or a round avatar with a round ring.
- **Actual:** The image/fallback is clipped to rounded-lg (6px) but the Avatar's ::after hairline border keeps rounded-full, so a circle is drawn inside/over the rounded square: visible as a grey circle cutting the corners of the TA fallback and around The Forge's logo.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/tenant-menu.tsx:277-279 and packages/react/src/components/nav-user.tsx:198-200 override `rounded-full` with `rounded-lg` on Avatar/AvatarImage/AvatarFallback but not the `after:rounded-full` border that components/ui/avatar.tsx:20 adds (computed ::after border-radius 3.3e7px vs root 6px).
- **Fix in:** T68.6

### UX-060: The keyboard-shortcut sheet opens with the focus ring on its 'Single-key shortcuts' switch

- **Area:** Shell and navigation, ShortcutSheet
- **Where:**
  - Any panel page › press ?
- **Steps:** 1. On /admin/forge/posts press ? (Shift+/). 2. Look at the switch at the bottom of the sheet; press Space.
- **Seen at:** 1440, 390 px; light, dark; Chromium, WebKit
- **Screenshots:** `shell-vi-editor-shortcuts.png`, `shell-shortcuts-admin-390-dark-chromium.png`
- **Expected:** Focus on the sheet itself or its close button (a reference sheet has nothing to act on first); a stray Space should not change a setting.
- **Actual:** The first tabbable element, the switch that turns single-key shortcuts off, receives focus with :focus-visible, so the sheet opens with a ring at its bottom and the very key a keyboard user presses next (Space) turns their shortcuts off.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/shortcut-sheet.tsx:119 renders ResponsiveDialogContent without an initial focus target, and components/patterns/responsive-dialog.tsx:25-31 places the close button after the children, so UI SDK's dialog focuses the first tabbable child, the switch.
- **UI SDK:** UI SDK behaves as documented: "initialFocus defaults to auto: the first focusable element" (docs/popups.md:85). Halogen should pass `initialFocus="content"`, which "focuses the dialog itself so reading starts at the top" (docs/components/dialog.md:165).
- **Fix in:** T68.3

### UX-061: The pre-hydration loading shell does not match the app it hands over to: narrower sidebar, a different item list and positions, a different content inset

- **Area:** Shell and navigation, Server loading shell (crates/halogen app.html, data-halogen-shell="app")
- **Where:**
  - every full page load of /admin (shown until the renderer's bundle runs; ~0.5 s locally, longer on a slow network)
- **Steps:** 1. Hard-reload /admin/forge/posts (or block /vendor/halogen-react/app.js to hold the shell). 2. Compare the shell with the page once it mounts.
- **Seen at:** 1440, 1024 (sidebar breakpoint lg) px; light, dark; Chromium, WebKit
- **Screenshots:** `cross-shell-vs-final-1440.png`, `cross-shell-only-1440-light.png`, `cross-film-postedit-500.png`, `cross-film-postedit-800.png`
- **Expected:** A loading skeleton has the final layout's geometry so the swap is seamless (Halogen's own placeholders follow this rule; web.dev CLS guidance). The sidebar should be the registry sidebar's 16rem (packages/react/src/components/ui/sidebar.tsx:31 SIDEBAR_WIDTH), list the same items in the same collapsed/expanded state, and the content should start at the page padding.
- **Actual:** Shell sidebar 232 px wide vs 256 px in the app, so the whole content jumps 24 px sideways at hand-over; the shell lists no Dashboard item and no tenant row, so every label sits at a different y (Activity at 60 vs 160); it shows the collapsed 'Administration' group expanded with Staff/Website/Analytics/Search Console; no icons; content padding 24 px vs 32 px at xl. The hand-over is a visible jump of both columns (not caught by CLS because the shell is removed, not moved).
- **Severity:** minor
- **Suspected cause (Halogen):** crates/halogen/resources/views/app.html:22 (`width: var(--shell-width, 14.5rem)` vs SIDEBAR_WIDTH 16rem), :32 (`.content` padding 1.5rem, not --page-padding), :50-58 (iterates panel.navigation groups/items: ignores the group's collapsed state, renders no item without a group label row/the dashboard item and no tenant menu row).
- **Fix in:** T68.6

### UX-062: The sidebar's navigation jumps 56 px down on every full page load when the tenant menu's chunk arrives

- **Area:** Shell and navigation, AppSidebar › TenantMenu (lazy, Suspense without fallback)
- **Where:**
  - every /admin/forge page on a full load (dashboard, lists, forms, records, calendar, activity) — sidebar-content moves from y=64 to y=120
  - the same for the topbar placement (app-sidebar-header.tsx:79)
- **Steps:** 1. Load any panel page with a hard reload (e.g. /admin/forge/posts). 2. Watch the sidebar: Dashboard/Activity/groups paint, then drop by 56 px when 'The Forge' tenant switcher appears above them. 3. Measure with PerformanceObserver('layout-shift').
- **Seen at:** 1440, 1024 px; light, dark; Chromium (layout-shift API); visible in WebKit too
- **Screenshots:** `cross-film-postedit-800.png`, `cross-film-postedit-1200.png`, `cross-skel-posts-first.png`, `cross-skel-posts-final.png`
- **Expected:** The sidebar header reserves the tenant menu's row (a 48 px skeleton or the tenant's name without the menu) so the navigation does not move after first paint (WCAG-adjacent: CLS; Halogen's own Suspense boundaries elsewhere pass a sized fallback).
- **Actual:** Layout-shift entry on every page load: sidebar-content prev[0,64,255,820] → cur[0,120,255,764], score ≈0.006 per load; a visible jump of the whole navigation under the cursor.
- **Severity:** minor
- **Suspected cause (Halogen):** packages/react/src/components/app-sidebar.tsx:103-105 — `<Suspense><TenantMenu placement="sidebar" /></Suspense>` with no fallback for the lazy TenantMenu (app-sidebar.tsx:30); same at packages/react/src/components/app-sidebar-header.tsx:79-81.
- **Fix in:** T68.6

## Polish issues

### UX-063: AI access: "Connected clients" heading and description spacing differs from "Personal access tokens"

- **Area:** Auth and account, AiAccess
- **Where:**
  - /admin/forge/staff/2 — AI access section
- **Steps:** 1. Open a staff member's View page. 2. Scroll to AI access and compare the two sub-headings with their descriptions.
- **Seen at:** 1440, 390 px; light, dark; Chromium
- **Screenshots:** `records-staff-ai-access-a.png`, `records-staff-ai-access-b.png`
- **Expected:** Both groups have the same legend-to-description gap.
- **Actual:** Personal access tokens has a 4 px gap; Connected clients' description sits tight under (overlapping by 4 px the legend box) its legend.
- **Severity:** polish
- **Suspected cause (Halogen):** packages/react/src/components/ai-access.tsx:148-153 wraps the tokens legend and description in a `flex flex-col gap-1` div, while :222-226 puts the clients legend and FieldDescription straight in the FieldSet, where shadcn's FieldDescription pulls up after a legend.
- **Fix in:** T68.7

### UX-064: MFA challenge leaves a 48 px hole between Verify and 'Back to login'; auth pages style their secondary link two ways

- **Area:** Auth and account, MultiFactorChallenge / EmailVerificationPrompt
- **Where:**
  - /admin/multi-factor-authentication/challenge (admin after password, no recovery codes)
  - /admin/verify-email (invited@example.com) — 'Log out' as an un-underlined link button, while /admin/login 'Forgot password?' and the challenge's 'Back to login' are underlined text links
- **Steps:** 1. In a fresh context log in as test@example.com / password. 2. Stop on the code page (don't submit). 3. Compare with /admin/verify-email as invited@example.com.
- **Seen at:** 1440, 390 px; light, dark; Chromium
- **Screenshots:** `shell-mfa-challenge-1440-light-chromium.png`, `shell-verify-email-1440-light-chromium.png`
- **Expected:** The link right below the button at the form's usual gap, and one style for an auth page's secondary link.
- **Actual:** An empty 0-height div between Verify and 'Back to login' takes two of the column's gaps (Verify bottom 506 px, link top 554 px at 390); the verify-email page's 'Log out' is a Button variant=link (underline on hover only) while the other pages underline theirs.
- **Severity:** polish
- **Suspected cause (Halogen):** packages/react/src/pages/Auth/MultiFactorChallenge.tsx:61-78 always renders the `flex flex-col items-center gap-1` wrapper even when neither the resend nor the recovery-code button shows; pages/Auth/EmailVerificationPrompt.tsx:26-31 (and the challenge's logged-in branch, MultiFactorChallenge.tsx:95-100) use <Button variant="link"> where the others use an underlined Link.
- **Fix in:** T68.7

### UX-065: The tenant registration page submits with 'Save changes'

- **Area:** Auth and account, Schema page (tenant registration)
- **Where:**
  - /admin/new — Register publication (admin)
- **Steps:** 1. As the admin open the tenant menu › Register publication.
- **Seen at:** 1440, 768 px; light, dark; Chromium
- **Screenshots:** `shell-new-admin-1440.png`, `shell-sw-admin-chromium-_admin_new-768-light.png`
- **Expected:** A verb for what happens: Filament's RegisterTenant page submits with 'Register' (filament-6.x panels RegisterTenant::getRegisterFormAction).
- **Actual:** An empty form for a new publication ends with 'Save changes', the edit wording.
- **Severity:** polish
- **Suspected cause (Halogen):** The schema page's submit falls back to `resources.form.save` ('Save changes', crates/halogen/resources/lang/en.json:423) for the tenant registration page (examples/demo/src/admin/pages/publications/register_publication.rs sets no label).
- **Fix in:** T68.7

### UX-066: Stacked bar chart rounds every segment, leaving notches between stacked series

- **Area:** Dashboards, widgets and custom pages, ChartWidget (bar, stacked)
- **Where:**
  - /admin/forge/posts — header widget "Published per week"
- **Steps:** 1. Open Posts. 2. Look at a week whose bar stacks two sections (e.g. Oct 19).
- **Seen at:** 1440, 1024, 768, 390 px; light, dark; Chromium
- **Screenshots:** `records-stacked-bar-junction-a.png`, `records-hw-posts-0-chromium-1440-light-a.png`
- **Expected:** A stacked bar reads as one column: shadcn's stacked bar chart rounds only the outer ends (radius [0,0,4,4] on the bottom series and [4,4,0,0] on the top; .claude/references/ui/apps/v4/registry/new-york-v4/charts/chart-bar-stacked.tsx:69-75).
- **Actual:** Every segment has radius 4 on all corners, so each join between sections shows two rounded corners and a notch.
- **Severity:** polish
- **Suspected cause (Halogen):** packages/react/src/components/widgets/chart.tsx:247 — `<Bar ... stackId={stackId} radius={4}>` for every series, stacked or not.
- **Fix in:** T68.7

### UX-067: A new repeater item is titled '3. Item 3' — the number is shown twice

- **Area:** Forms and fields, Repeater (item_numbers + item_label)
- **Where:**
  - /admin/forge/meetups/6/edit — Speakers › Add speaker
- **Steps:** 1. Open /admin/forge/meetups/6/edit. 2. Press Add speaker.
- **Seen at:** 1440 px; light; Chromium
- **Screenshots:** `forms-meet2-speakers-after-1440-light-a.png`, `forms-meet2-speakers-added-1440-light-a.png`
- **Expected:** '3. New speaker' or '3.' alone until the name is typed (Filament shows the item label or nothing, never a doubled index).
- **Actual:** The empty item's heading reads '3. Item 3': item_numbers prefixes '3.' and the fallback label adds 'Item 3'.
- **Severity:** polish
- **Suspected cause (Halogen):** packages/react/src/components/fields/repeater.tsx:85-90 and :845 — with itemNumbers and an item_label, an item whose label is empty falls back to forms.fields.repeater.item ("Item :position", crates/halogen/resources/lang/en.json:682), which is then wrapped in forms.fields.repeater.numbered, so the position shows twice.
- **Fix in:** T68.4

### UX-068: An invalid field colours the user's typed value red, not just its label and border

- **Area:** Forms and fields, Field (data-invalid) › Input
- **Where:**
  - /admin/forge/issues/create — Subject after a failed Next, then typing
  - every TextInput/Textarea with an error
  - /admin/forge/website/redirects/create — Old link (computed colour rgb(248,153,150) in dark)
- **Steps:** 1. Open /admin/forge/issues/create, press Next. 2. Type into Subject.
- **Seen at:** 1440 px; light, dark; Chromium
- **Screenshots:** `forms-issue-step2-1440-light-a.png`, `forms-invalid-typed-red-1440-dark.png`
- **Expected:** Label, border and message in the danger colour; the value keeps the foreground colour (the shadcn Input sets no text colour, so the value inherits — but Halogen's inputs set their own placeholder/foreground and could set text-foreground like Filament's inputs, whose value stays neutral when invalid).
- **Actual:** 'UIAudit issue' is drawn in red inside the red-bordered input, which reads as if the text itself were wrong, and stays red until the next validation clears the error.
- **Severity:** polish
- **Suspected cause (Halogen):** packages/react/src/components/ui/field.tsx:55 — Field applies `data-[invalid=true]:text-destructive` to the whole field (as shadcn's style-nova .cn-field does, references/ui apps/v4/registry/styles/style-nova.css:631-633), and components/ui/input.tsx sets no text colour, so the control inherits it. A text-foreground on Halogen's controls (or the FieldLabel only) avoids it.
- **Fix in:** T68.2

### UX-069: Date range's time-zone note drops below the inputs when a field error shows

- **Area:** Forms and fields, DateRangePicker › ZoneNote
- **Where:**
  - /admin/forge/meetups/create — When, after Create with empty dates
- **Steps:** 1. Open /admin/forge/meetups/create. 2. Press Create without filling the dates.
- **Seen at:** 1440 px; light; Chromium
- **Screenshots:** `forms-meet-when-errors-1440-light-a.png`
- **Expected:** 'GMT+7' stays on the controls' line, as it does without errors (forms-meet-when-edit-1440-light-a.png) and as the single date-time picker's note does.
- **Actual:** With the error lines under each end, the note sits ~32 px lower (note 531–548 px vs controls 499–531 px), floating between the controls and the error text.
- **Severity:** polish
- **Suspected cause (Halogen):** packages/react/src/components/fields/date-range-picker.tsx:150-154 — the note is `self-end pb-1.5` in the row of end columns, so it aligns to the bottom of a column that includes its FieldError; it should align with the control row (e.g. be inside the controls' flex row or align to the inputs).
- **Fix in:** T68.1

### UX-070: Disabled radio option keeps a full-strength label

- **Area:** Forms and fields, Radio (disable_option_when)
- **Where:**
  - /admin/forge/issues/6/edit — Schedule › Status › Sent
- **Steps:** 1. Open /admin/forge/issues/6/edit, go to Schedule. 2. Look at Status › Sent (not offered).
- **Seen at:** 1440 px; light; Chromium
- **Screenshots:** `forms-issue-status-radio-1440-light.png`
- **Expected:** The whole option reads as disabled — circle and label at reduced opacity, as shadcn's Field/RadioGroup do (FieldLabel group-data-[disabled=true]:opacity-50, references/ui apps/v4/registry/bases/base/ui/field.tsx) and Filament's radio does.
- **Actual:** Only the circle is at opacity 0.5; the label 'Sent' stays rgb(18,20,24) at opacity 1, so the option looks choosable until it ignores the click.
- **Severity:** polish
- **Suspected cause (Halogen):** packages/react/src/components/fields/radio.tsx:34-45 — the option's <Field> gets no data-disabled when the option is disabled, so FieldLabel's group-data-[disabled=true]/field:opacity-50 never applies; only the RadioGroupItem dims.
- **Fix in:** T68.2

### UX-071: Single-file upload's hint says 'Up to 2048 KB each' and doesn't state the image's required size or shape

- **Area:** Forms and fields, FileUpload
- **Where:**
  - /admin/forge/posts/create — Cover (single file, min width 640, 16:9)
  - Staff avatar, Speaker headshot (single files: 'Up to 1024 KB each.')
- **Steps:** 1. Open /admin/forge/posts/create and look at the Cover drop zone.
- **Seen at:** all px; light, dark; Chromium
- **Screenshots:** `forms-cover-small-1440-light-a.png`, `forms-cover-small-390-dark-b.png`
- **Expected:** A single-file field says 'Up to 2048 KB.'; a field with image_dimensions/aspect ratio says what it takes (e.g. '16:9, at least 640 px wide') before the user picks a file, as Filament's FileUpload shows its constraints only through validation but Halogen already prints a constraint line here.
- **Actual:** 'Up to 2048 KB each.' on a field that takes one file, and nothing about the 640 px / 16:9 requirement, which the user learns only from a rejection.
- **Severity:** polish
- **Suspected cause (Halogen):** packages/react/src/components/fields/file-upload.tsx:190 — always uses forms.fields.file_upload.max_size ('Up to :size KB each.', crates/halogen/resources/lang/en.json:570), with no single-file variant and no dimension/aspect line.
- **Fix in:** T68.4

### UX-072: Table repeater's row actions and drag handle sit 6 px below the row's inputs

- **Area:** Forms and fields, Repeater::table
- **Where:**
  - /admin/forge/meetups/6/edit — Agenda (every row)
- **Steps:** 1. Open /admin/forge/meetups/6/edit. 2. Look at a row of the Agenda table: handle, inputs, Clone and Delete.
- **Seen at:** 1440, 1024 px; light; Chromium
- **Screenshots:** `forms-agenda-row-1440-light.png`, `forms-meet2-agenda-1440-light-a.png`
- **Expected:** Handle, inputs and row buttons share one centre line (Filament's table repeater vertically centres its actions with the inputs).
- **Actual:** The 32 px inputs centre at y=3156 while the 28 px handle, Clone and Delete buttons centre at y=3162 (1440) — 6 px low; same at 1024 (3862.7 vs 3868.7).
- **Severity:** polish
- **Suspected cause (Halogen):** packages/react/src/components/fields/repeater.tsx:145 and :154-157 — the handle cell keeps the table cell's default vertical alignment and padding, and the actions cell is `align-top` with the cell's p-2 plus an inner `py-1`, while the field cells are `align-top px-2 py-2`; the button row's top therefore starts lower than the inputs' and its 28 px buttons don't centre on the 32 px controls.
- **Fix in:** T68.4

### UX-073: Column manager's pin and move buttons are icons with no tooltip

- **Area:** Lists and tables, ColumnManager
- **Where:**
  - /admin/forge/posts — View › Columns (Pin, Move up, Move down on each of 14 columns)
- **Steps:** 1. Open /admin/forge/posts, View › Columns. 2. Hover the pin icon next to 'ID'.
- **Seen at:** 1440 px; light; Chromium
- **Screenshots:** `lists-posts-columns-pinhover-light.png`
- **Expected:** Icon-only buttons show their name on hover/focus (shadcn: wrap icon buttons in Tooltip; Halogen's own row icon buttons and the polling toggle do — 'Pause live updates').
- **Actual:** Hovering 'Pin ID' shows only a hover background; the name exists as aria-label only. The pushpin icon gives no hint whether a column is pinned or what pinning does, and the 'Auto' width boxes have no visible label either.
- **Severity:** polish
- **Suspected cause (Halogen):** packages/react/src/components/column-manager.tsx:190-215 — Buttons with aria-label and no Tooltip.
- **Fix in:** T68.5

### UX-074: Import dialog's column-mapping selects have ragged widths, and the row limit prints as '10000'

- **Area:** Lists and tables, ImportDialog (mapping step)
- **Where:**
  - /admin/forge/posts — Import › choose a CSV › Columns
- **Steps:** 1. Open /admin/forge/posts, Import. 2. Choose any CSV file. 3. Look at the right edge of the column list and the description.
- **Seen at:** 1440, 1024 px; light, dark; Chromium
- **Screenshots:** `lists-posts-import-step2-light.png`, `lists-import-mapping-dark-1024.png`
- **Expected:** The mapping selects form one aligned column of equal width (a two-column label/control grid), and numbers follow the locale ('10,000').
- **Actual:** Select widths 214 / 187 / 211 / 205 / 192 px at 1024 (left edges 538–565 px) although four show the same 'Don't import', so the column's left edge zigzags; the description says 'at most 10000 rows'.
- **Severity:** polish
- **Suspected cause (Halogen):** packages/react/src/components/import-dialog.tsx:117-130 — label and control are both flex-1 in a horizontal Field, so the control's share follows the label's length; packages/react/src/components/import-dialog.tsx:96 passes importer.maxRows unformatted to imports.dialog.description.
- **Fix in:** T68.5

### UX-075: Subscribers' filter sidebar says 'Segment' twice: the collapsible section and the query builder inside it

- **Area:** Lists and tables, Filters form (FiltersSection + QueryBuilder)
- **Where:**
  - /admin/forge/subscribers — filters sidebar
- **Steps:** 1. Open /admin/forge/subscribers at 1440. 2. Read the sidebar under Confirmed.
- **Seen at:** 1440, 1024 px; light; Chromium
- **Screenshots:** `lists-subs-filters-light-1440.png`
- **Expected:** One heading per group (e.g. the section 'Segment' with the builder's own label hidden, as the 'Subscription' section's filters each carry their own label).
- **Actual:** 'Segment ⌄' (section trigger), its description, then a second 'Segment' label over the builder.
- **Severity:** polish
- **Suspected cause (Forge):** examples/demo/src/admin/resources/subscribers.rs:197 QueryBuilder::new().label("Segment") inside FiltersSection::new("Segment") at examples/demo/src/admin/resources/subscribers.rs:216.
- **Fix in:** T68.8

### UX-076: Agenda (nested resource) sub-navigation item has no icon and its label is out of line; slot times show seconds

- **Area:** Records, actions and modals, SubNavigation item for a nested resource; TextColumn time
- **Where:**
  - /admin/forge/meetups/6 and /admin/forge/meetups/6/agenda-items — "Agenda" in the record sub-navigation; Agenda table "Starts at"
- **Steps:** 1. Open a meetup View. 2. Compare "Agenda" with "View" and "Edit" in the sub-navigation. 3. Open Agenda and read "Starts at".
- **Seen at:** 1440, 1024, 768, 390 px; light, dark; Chromium
- **Screenshots:** `records-sw-chromium-meetups_6-1440-light.png`, `records-agenda-1440.png`
- **Expected:** Every sub-navigation item has an icon (or none do) so the labels line up; times read to the minute as the panel's form_defaults(without_seconds) and the meetup View ("9:00 PM") do.
- **Actual:** "Agenda" starts 32 px left of "View"/"Edit" labels because it has no icon; "Starts at" reads 18:00:00, 18:30:00 with seconds.
- **Severity:** polish
- **Suspected cause (Forge):** examples/demo/src/admin/resources/agenda_items.rs — the resource sets no navigation icon and its TextColumn::new(AgendaItem::starts_at) (:35) has no .time() format; Halogen could fall back to an icon or reserve the icon slot in packages/react/src/components/sub-navigation.tsx.
- **Fix in:** T68.8

### UX-077: In a confirmation with an icon, the icon floats 64 px away from the heading and description

- **Area:** Records, actions and modals, ActionModal confirmation (AlertDialog with AlertDialogMedia)
- **Where:**
  - /admin/forge/venues — row ⋯ › Delete
  - every danger/confirmation action opened from a table row or bulk bar (Delete, Mark as spam…) at ≥ sm
- **Steps:** 1. Open /admin/forge/venues. 2. Row actions (⋯) › Delete. 3. Look at the gap between the warning icon and 'Delete The Forge Loft?'.
- **Seen at:** 1440, 1024, 768 px; light, dark; Chromium
- **Screenshots:** `cross-alert-gap-light-1440.png`, `cross-alert-gap-dark-1440.png`, `cross-rowdialog-delete-light.png`
- **Expected:** The media sits next to the text with the header's gap (gap-x-4 = 16 px), as in shadcn's alert dialog with media at its default width (registry alert-dialog: content `sm:max-w-sm`, header grid with implicit auto columns).
- **Actual:** The header grid's two implicit auto columns stretch to share the free space of the wider dialog: grid-template-columns 88px 312px, so the 40 px icon is left at the start and the title begins 64 px after it; the text block looks detached and off-centre.
- **Severity:** polish
- **Suspected cause (Halogen):** packages/react/src/components/actions/action-modal.tsx:228 widens the confirmation to `modalWidth(action.modalWidth, 'md')` (sm:max-w-md!, packages/react/src/lib/modal-width.ts:6), while the registry header (packages/react/src/components/ui/alert-dialog.tsx:66, AlertDialogHeader) has no grid-template-columns, so auto tracks absorb the extra width. Needs `grid-cols-[auto_1fr]` when media is present (or keep the registry's sm width for confirmations).
- **Fix in:** T68.7

### UX-078: Post View shows two sections both titled "Activity"

- **Area:** Records, actions and modals, Infolist Section + record activity log (The Forge post View)
- **Where:**
  - /admin/forge/posts/23, /admin/forge/posts/58 (every post View)
- **Steps:** 1. Open any post View and scroll to the bottom.
- **Seen at:** 1440, 1024, 768, 390 px; light, dark; Chromium
- **Screenshots:** `records-sw-chromium-posts_23-1440-light.png`, `records-sw-chromium-posts_58-1440-light.png`
- **Expected:** One "Activity" section, or two with distinct names (e.g. the Forge section named for what it lists).
- **Actual:** A collapsible Forge infolist section "Activity" is followed by Halogen's activity-log card also titled "Activity" with "View in the activity log".
- **Severity:** polish
- **Suspected cause (Forge):** examples/demo/src/admin/resources/posts.rs:502 — the infolist adds its own Section named "Activity" next to the activity log Halogen renders on the View (packages/react/src/pages/Resources/View.tsx).
- **Fix in:** T68.8

### UX-079: Record View without an infolist mixes two label styles and two label-to-value gaps

- **Area:** Records, actions and modals, RecordView ReadOnlyForm / FieldValue / FileUpload in view
- **Where:**
  - /admin/forge/staff/2 — Profile tab: Name, Email, Bio (4 px gap) vs Role, Time zone, Email verified (8 px gap); Avatar label 14 px dark like a form label
- **Steps:** 1. Open a staff member's View page. 2. Compare the labels and spacing of Name/Email/Bio, Role/Time zone/Email verified and Avatar.
- **Seen at:** 1440, 390 px; light, dark; Chromium
- **Screenshots:** `records-staff-avatar-a.png`, `records-staff-avatar-b.png`
- **Expected:** Every field read as a value has the entry's small muted label and one gap to its value, as on infolist View pages (entry.tsx Field, gap-2).
- **Actual:** Text inputs read with a 4 px gap, selects/date-times with 8 px, and the Avatar file upload keeps the form's 14 px foreground label, so the column looks uneven and Avatar reads as a heading.
- **Severity:** polish
- **Suspected cause (Halogen):** packages/react/src/components/entries/field-value.tsx:125 (ReadOnlyText uses gap-1 while EntryView's Field uses gap-2, packages/react/src/components/ui/field.tsx:55); FileUpload is not "presented" (packages/react/src/components/form-renderer.tsx:716 isPresented) so it renders as the disabled form field with FieldLabel.
- **Fix in:** T68.7

### UX-080: Visibility IconEntry is an icon alone with a raw lowercase accessible name and no tooltip

- **Area:** Records, actions and modals, IconEntry
- **Where:**
  - /admin/forge/posts/58 and /admin/forge/posts/23 — "Visibility"
- **Steps:** 1. Open a post View. 2. Look at Visibility (lock or globe) and inspect its name.
- **Seen at:** 1440, 390 px; light, dark; Chromium, WebKit
- **Screenshots:** `records-sw-chromium-posts_23-1440-light.png`, `records-more-menu-webkit-390-dark-w.png`
- **Expected:** An icon-only value carries its option label ("Private", "Public") as a tooltip and accessible name, as an IconColumn does.
- **Actual:** Only a lock or globe; its aria-label is the raw value "private"/"public" and no tooltip shows on hover, so sighted users must guess what the icon means.
- **Severity:** polish
- **Suspected cause (Forge):** examples/demo/src/admin/resources/posts.rs:455-457 — IconEntry::new(Post::visibility) sets icons and colors but no labels/icon_only, so IconValue (packages/react/src/components/columns/icon-column.tsx:60-75) falls back to the raw value as its name and shows no tooltip.
- **Fix in:** T68.8

### UX-081: Error pages offer 'Go to dashboard' in a panel that has no dashboard

- **Area:** Shell and navigation, Error page
- **Where:**
  - /write/forge/nope as the contributor — 'Về bảng điều khiển', which leads to the drafts list
- **Steps:** 1. Log in as the contributor. 2. Open /write/forge/nope.
- **Seen at:** 1440 px; light; Chromium
- **Screenshots:** `shell-err-contributor-_write_forge_nope-1440-light.png`
- **Expected:** A label for the panel's home ('Go home' / the home page's title), since the portal has no dashboard (examples/demo/README.md:393, home_url_using → drafts).
- **Actual:** The button reads 'Về bảng điều khiển' (Go to dashboard) and lands on 'Bài của tôi'.
- **Severity:** polish
- **Suspected cause (Halogen):** packages/react/src/pages/Error.tsx:41-43 always uses t('errors.actions.dashboard') for the link to panel.homeUrl.
- **Fix in:** T68.6

### UX-082: In Chromium the sticky action bar is tinted red-brown instead of the page's background

- **Area:** Shell and navigation, sticky-action-bar pattern
- **Where:**
  - every create/edit form's sticky action bar (e.g. /admin/forge/venues/1/edit, /admin/forge/meetups/6/edit), most visible in dark mode
- **Steps:** 1. Open /admin/forge/venues/1/edit in Chromium, dark theme. 2. Compare the bar's empty area with the page background, and with WebKit.
- **Seen at:** 1440, 390 px; dark (visible), light (faint pink); Chromium only (WebKit correct)
- **Screenshots:** `cross-eng-sticky-chromium-dark-390.png`, `cross-eng-sticky-webkit-dark-390.png`, `cross-kb-obscured-amenities-dark-crop.png`
- **Expected:** The bar is the chrome tone (--background, #0d0e11 dark / #f8f9fb light) at 92% opacity, as WebKit draws it: rgb(14,15,18).
- **Actual:** Chromium computes `oklch(0.164 0.0065 none / 0.92)` — the hue is lost ('none' → 0°), so the slightly bluish grey turns warm: sampled rgb(18,14,15) in dark and rgb(251,249,249) in light, a visible brownish band in dark mode. WebKit computes `oklch(0.164 0.0065 271 / 0.92)`.
- **Severity:** polish
- **Suspected cause (Halogen):** packages/core/css/patterns/sticky-action-bar.css:18 — `color-mix(in oklch, var(--background) 92%, transparent)`: mixing with `transparent` in a polar space leaves Chromium with a missing hue for the near-neutral background. Mixing in oklab/srgb (as Tailwind's `/92` modifier does) or `oklch(from var(--background) l c h / 0.92)` avoids it.
- **Fix in:** T68.6

### UX-083: Loading placeholders are sized to --control-h (36 px) while every control they stand for is 32 px, so forms, filters and list tabs shift as chunks arrive

- **Area:** Shell and navigation, FormRenderer ControlPlaceholder / FieldPlaceholder, DataTable tabs fallback
- **Where:**
  - /admin/forge — dashboard filter form: 'Days' date range placeholder is one 36 px bar; the final field adds From/To sub-labels and 32 px inputs: Section, Apply/Reset and every widget below shift down 18–22 px
  - /admin/forge/venues/1/edit — Amenities and the fields after it move up 6–8 px when their chunks land
  - /admin/forge/posts, /admin/forge/audience, /admin/forge/comments — list tabs fallback 36 px (48 px coarse) vs real tabs 32 px (50 px coarse): toolbar and table move 4 px
  - /admin/forge — chart cards grow from 131 to 159 px when their chunk arrives
- **Steps:** 1. Load the dashboard with JS chunks delayed (page.route delaying *.js by 1.2 s) and capture the first app paint. 2. Compare with the settled page. 3. Or measure layout-shift entries without throttling.
- **Seen at:** 1440 (with a mouse; on a coarse pointer both are 44 px) px; light; Chromium
- **Screenshots:** `cross-skel-dash-first.png`, `cross-skel-dash-final.png`, `cross-skel-posts-first.png`, `cross-skel-posts-final.png`
- **Expected:** A placeholder has the size of what replaces it (the code's own comment: 'Holds a control's place while its chunk loads, as tall as a text input', form-renderer.tsx:1012). A field with sub-labels (date range) holds their row too.
- **Actual:** Measured controls: input/select/input-group/date-picker all 32 px (registry h-8, packages/react/src/components/ui/input.tsx:14); --control-h resolves to 2.25rem = 36 px. Layout shifts: dashboard 0.0083 + 0.0026 (Section 247→269, Apply/Reset 331→349, charts 131→159), venue edit 0.0137, lists 0.007–0.017 (toolbar 578→574).
- **Severity:** polish
- **Suspected cause (Halogen):** packages/react/src/components/form-renderer.tsx:1013-1019 (`h-(--control-h)` placeholder) and :1023-1029 (FieldPlaceholder ignores a field's inner labels, e.g. the date range's From/To); packages/core/css/tokens.css:48 (--control-h 2.25rem) disagrees with the registry controls' h-8; packages/react/src/components/data-table.tsx:1689 (tabs fallback h-9 / pointer-coarse:h-12).
- **Fix in:** T68.4

### UX-084: The impersonation banner puts 'Stop impersonating' on a second line at every width

- **Area:** Shell and navigation, Banner pattern (status-banner) with actions
- **Where:**
  - Every panel page while impersonating (admin acting as An Pham)
  - Also resource-form and record-changed banners that pass actions
- **Steps:** 1. As an admin open Administration › Staff. 2. Row menu › Impersonate on An Pham. 3. Look at the banner at 1440.
- **Seen at:** 1440, 390 px; light; Chromium
- **Screenshots:** `shell-imp-banner-1440-light.png`, `shell-imp-banner-390.png`
- **Expected:** On a wide screen the one-sentence message and its button share one row, the button at the end (as the Banner's own doc comment says: 'its actions at the end'; Filament's impersonation banner keeps them on one line), like the one-line offline banner just above the same content.
- **Actual:** At 1440 a ~40-character message sits on row 1 and the button on row 2 under it, so the banner is ~76 px tall with 1,000 px of empty space beside the text; the same stack at 390.
- **Severity:** polish
- **Suspected cause (Halogen):** packages/core/css/patterns/banner.css:7-29 lays the banner out as a 2-column grid and forces `[data-banner-actions]` into `grid-column: 2` on a new row; packages/react/src/components/patterns/banner.tsx:16-17 documents the actions 'at the end'.
- **Fix in:** T68.6

## Causes behind several issues

- **Popups that render in place.** UI SDK renders dialogs, menus, popovers and tooltips where they are written and lifts them to the top layer, which keeps them in their parent's DOM, forms and selectors (`docs/popups.md`). Code written for portals breaks there: the nested form of the option-form and block dialogs (UX-001), the page header's child rules that reach a confirmation, the button group's `:last-child` that reaches a tooltip, and WebKit's top bar that makes room for an open menu.
- **Halogen's classes beside the registry's.** An undefined token (`--control-sm`, UX-002), a caller's `style` that replaces the registry's `--gap` (UX-003), thin `ring-1` focus rings, placeholders sized from `--control-h` while the registry's controls are `h-8`, and `sm` toolbar buttons beside default-height controls: each draws a control that differs from its neighbours.
- **Layouts that assume one row.** A fused group, a grouped toggle group, an inline label and a phone card each break when their content wraps or their container narrows.
- **Sticky layers with no scroll padding.** The top bar, the form's section links, the rich editor's toolbar and the action bar all stick, and nothing tells the browser to keep a focused control clear of them.
- **Catalog gaps.** The Forge's Vietnamese catalog lacks most of Halogen's keys, some server strings can't be translated per request, and validation messages come from laravel-rust in English.
