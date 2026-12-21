# Halogen docs audit, 2026-12-21

Research for a restructure and a shorter rewrite. Nothing in either repository was changed.

- **Measured:** `origin/main` at `86019e32f0`, exported with `git archive` (the local checkout sits at `5997565e6f`, 35 docs files older, same page set).
- **Site:** `halogenhq/website` at `f0554a5`, whose `halogen` submodule is `1dc9677` and `halogen-release` is `7f15b6e` (tag `v0.5.0`, 623 pages).
- **Words:** whitespace tokens of a page's body, front matter left out. An `::include` line counts as one token, so Shop samples are not counted. Total 722,326 body words; `wc -w` over the files, front matter included, gives 747,598.
- **Files:** `pages.csv` beside this file (627 rows), the scripts in `scripts/`, the raw outputs in `out_*.txt`.

## Key findings

1. **Many small pages.** 140 of 296 Rust pages (47%) are under 700 words, 37 under 400. Median Rust page 735 words, Go 830. Guides hold 37% of the words, reference 22%, component pages 20%.
2. **Biggest win is merging.** The draft map in section 4 takes 627 files to 335 (Rust 296 to 156, Go 294 to 154, Shared 37 to 25) and keeps every slug that the site, the plugins and the repository link to, bar 19. With per-type length caps the words drop from 722k to about 414k (57%); the frozen upgrade guides keep their 38.6k.
3. **Rust and Go repeat each other.** 134,808 of 289,272 Rust prose words (46.6%) appear word for word in the Go page, in runs of 8+ words with inline code masked. `integrations` is 75% identical, 69 page pairs are 70% or more. Readers never see both, so this costs maintenance, not page length.
4. **Within one language, verbatim repetition is low (3.1%).** The waste is one subject told on several pages: performance on 3 pages (7.8k words), authorization on 5, testing in 3 layers (73 `Testing` sections, 17 testing guides, a 5.8k-word reference), install, quickstart and tutorial overlapping, and each table column restated by its infolist entry.
5. **Shared copies almost nothing verbatim (4% at most).** Its problem is split subjects: custom elements over 3 pages, renderers over 4, themes over 4, the HTTP API over 3.
6. **Reference content duplicates the API docs.** 18 Rust and Shared pages are 40% or more tables, 66 component pages have an `Options` section (15.3k Rust words) whose options their H3s then repeat, and the docs already carry 2,497 links to docs.rs and pkg.go.dev. `testing/reference` alone has 414 docs.rs links in 5.8k words.
7. **Hard constraint: sample IDs carry the page path.** `docs_pages` refuses a region not named `<page>/<name>` and Go regions not named after their Rust page's. The draft renames 570 Rust regions, 559 Go regions and 145 frozen scenes, and retargets 2,909 in-docs links, 1,156 `related`/`prerequisites` entries and 246 of the demo coverage map's 647 links. 108 anchors would collide on merged pages. Go must stay a subset of Rust, so each section moves in both languages in one change.
8. **Hard constraint: links from outside `docs/`.** 90 in the repository: published crate docs (`halogen-macros`, `halogen`, `halogen-react`, `halogen-schema`), the Rust doctor and Go's boot errors, `CHANGELOG.md` (24), 9 READMEs, `SECURITY.md`, `CONTRIBUTING.md`. Plus the site's blog (23) and data (16), the plugins' `built-in.toml` (27 slugs) and 3 plugin READMEs. 89 of the repository's 90 use `/<language>/docs/0.x/...`, which outlives any release.
9. **Site behaviour.** Nav comes from each `meta.json`; `0.x` is `halogen-release` at `v0.5.0`, `main` is `halogen`. A restructure on `main` shows only under `/<language>/docs/main/` until 0.6.0 moves `halogen-release`. The version switch falls back to the version index for a moved page, and the local link check (`serve out`) never sees redirects.
10. **Redirects: Cloudflare `_redirects`.** Next's `redirects()` is unsupported with `output: 'export'`. Put `public/_redirects` in the website; `next build` copies it to `out/`; `cf@1.0.0`'s `cf deploy out` reads `<assets dir>/_redirects` and uploads it as asset config (verified in its `dist`). Limits are 2,000 static and 100 dynamic rules, and a redirect wins even where an asset exists, so list `main` now and `0.x` when 0.6.0 ships. The draft needs about 1,170 lines for both versions.

## 1. The nav tree

The full list is `pages.csv`: `path, language, words, section, type, title`, then `fm_type` (front matter), `nav_group` and `nav_order` (from `meta.json`), `prose_words` (outside fences), `fenced_words`, `includes`, `previews`, `regions` (Shop regions named after the page), `scenes` (frozen scenes in `conformance/previews`), `rust_go_same_pct` (section 3.2) and `draft_target` (section 4).

### Sections

| Band                 | Section            | Title                      | Rust pages | Rust words  | Go pages | Go words    | Avg Rust page |
| -------------------- | ------------------ | -------------------------- | ---------- | ----------- | -------- | ----------- | ------------- |
| Start                | `getting-started`  | Getting started            | 10         | 6,241       | 10       | 6,700       | 624           |
| Start                | `tutorial`         | Tutorial                   | 11         | 5,577       | 11       | 4,989       | 507           |
| Start                | `concepts`         | Concepts                   | 9          | 12,201      | 9        | 12,664      | 1,356         |
| Build                | `panels`           | Panels                     | 16         | 13,325      | 16       | 14,172      | 833           |
| Build                | `resources`        | Resources                  | 26         | 26,928      | 26       | 30,645      | 1,036         |
| Build                | `pages`            | Pages                      | 3          | 2,911       | 3        | 3,120       | 970           |
| Build                | `forms`            | Forms                      | 40         | 47,563      | 40       | 51,708      | 1,189         |
| Build                | `layouts`          | Layout components          | 8          | 7,469       | 8        | 7,309       | 934           |
| Build                | `tables`           | Tables                     | 35         | 34,509      | 35       | 35,366      | 986           |
| Build                | `infolists`        | Infolists                  | 10         | 10,872      | 10       | 11,279      | 1,087         |
| Build                | `actions`          | Actions                    | 15         | 10,743      | 15       | 12,753      | 716           |
| Build                | `widgets`          | Dashboards and widgets     | 6          | 7,471       | 6        | 8,235       | 1,245         |
| Build                | `notifications`    | Notifications              | 5          | 2,864       | 5        | 3,961       | 573           |
| Connect              | `users-and-access` | Users and access           | 15         | 10,021      | 15       | 11,386      | 668           |
| Connect              | `tenancy`          | Tenancy                    | 6          | 2,833       | 6        | 2,789       | 472           |
| Connect              | `realtime`         | Realtime and collaboration | 6          | 3,749       | 6        | 4,503       | 625           |
| Connect              | `integrations`     | APIs and AI                | 10         | 13,050      | 10       | 13,519      | 1,305         |
| Extend               | `extending`        | Extending Halogen          | 8          | 10,820      | 8        | 11,814      | 1,352         |
| Extend               | `plugins`          | Plugins                    | 5          | 11,505      | 5        | 12,737      | 2,301         |
| Verify and operate   | `testing`          | Testing                    | 19         | 19,207      | 19       | 21,737      | 1,011         |
| Verify and operate   | `deployment`       | Deployment and operations  | 11         | 11,851      | 11       | 12,445      | 1,077         |
| Look up and maintain | `reference`        | Server reference           | 17         | 27,695      | 17       | 32,356      | 1,629         |
| Look up and maintain | `upgrade`          | Upgrade guides             | 5          | 26,468      | 3        | 12,163      | 5,294         |
| Shared               | `shared`           | Shared                     | 37         | 58,103      |          |             | 1,570         |
|                      | **Total**          |                            | **296**    | **325,873** | **294**  | **338,350** | 1,101         |

Shared adds 58,103 words: 722,326 in all. `docs/go/known-missing.json` is empty, so Go has every Rust page except the historic upgrade guides `0-3` and `0-2`.

### Pages, Rust words / Go words

Sidebar groups from `meta.json` are in italics.

**Start**

- `getting-started` (Getting started, 6,241/6,700): index 411/440; alternatives 552/561; compatibility 631/734; installation 628/721; development 526/711; quickstart 591/724; new-to-laravel 608/728; coming-from-filament 610/703; coding-agents 1,050/724; example-apps 634/654
- `tutorial` (Tutorial, 5,577/4,989): index 420/362; set-up 580/560; products 771/630; roles 369/328; customers 377/363; orders 554/493; actions 437/370; view-page 489/367; dashboard 480/478; tests 493/467; ship 607/571
- `concepts` (Concepts, 12,201/12,664): index 404/531; request-lifecycle 720/1,028; schema-and-renderers 777/880; type-safety 896/1,249; authorization 702/933; writes 962/1,137; three-doors 1,187/1,188; performance 5,332/4,463; security 1,221/1,255

**Build**

- `panels` (Panels, 13,325/14,172): index 378/427; _Guides:_ middleware 500/469; multiple-panels 563/712; navigation 1,127/1,330; clusters 1,129/1,012; user-menu 461/483; branding 637/793; layout 873/881; command-palette 571/603; errors 487/605; breadcrumbs 565/480; languages 1,337/1,308; time-zones 417/574; _Reference:_ configuration 2,251/2,056; colors 751/983; icons 1,278/1,456
- `resources` (Resources, 26,928/30,645): index 407/519; _Guides:_ create-a-resource 1,376/1,472; list-page 1,176/1,446; create-page 364/572; edit-page 598/742; view-page 510/569; authorization 1,725/2,219; scoping 521/566; labels-and-urls 1,700/1,677; simple-resources 373/519; relation-managers 2,079/2,095; record-pages 1,274/1,335; nested-resources 784/983; global-search 1,156/1,377; widgets 375/671; lifecycle-hooks 700/763; replacing-writes 591/688; stale-saves 442/568; soft-deletes 551/787; exports 1,202/1,262; imports 1,264/1,362; lenses 846/908; record-stores 1,338/1,333; linking 347/625; activity-log 2,309/2,510; _Reference:_ definition 2,920/3,077
- `pages` (Pages, 2,911/3,120): index 331/351; schema-pages 1,913/1,869; custom-pages 667/900
- `forms` (Forms, 47,563/51,708): index 432/586; form-state 796/1,261; _Guides:_ validation 853/1,186; expressions 891/1,022; dependent-options 480/576; live-fields 966/1,039; field-authorization 482/472; transforming-values 589/787; extra-inputs 463/689; drafts-and-autosave 511/603; tree-selects 351/360; translatable-fields 2,271/2,233; _Reference:_ field-basics 2,187/2,316; validation-rules 2,368/2,792; form-actions 790/1,160; _Fields:_ text-input 3,513/3,508; textarea 758/738; one-time-code-input 281/367; select 2,834/2,712; relationship-select 1,711/1,640; morph-to-select 1,524/1,617; checkbox-list 2,476/2,354; radio 1,272/1,109; toggle-buttons 1,447/1,192; toggle 654/755; checkbox 497/433; date-time-picker 1,382/1,301; date-range-picker 1,422/1,509; time-picker 604/549; color-picker 505/461; slider 453/548; hidden 393/419; file-upload 2,145/2,903; rich-editor 1,917/2,424; markdown-editor 915/1,135; code-editor 354/421; tags-input 1,003/1,191; key-value 896/1,009; repeater 2,782/2,807; builder 1,395/1,524
- `layouts` (Layout components, 7,469/7,309): index 355/367; _Guides:_ compose 726/581; _Reference:_ section-and-fieldset 1,862/1,662; grid-and-flex 849/878; fused-group 530/575; tabs 1,041/994; wizard 1,102/1,236; content 1,004/1,016
- `tables` (Tables, 34,509/35,366): index 484/515; _Guides:_ search 1,966/1,945; sort 868/863; pagination 860/828; tabs 695/678; grouping 662/694; summaries 1,217/1,226; editable-cells 563/520; reordering 1,075/1,190; layout 650/750; empty-state 302/354; saved-views 506/580; custom-data 662/692; client-side 499/573; large-tables 1,406/1,406; filter-layout 595/750; _Columns:_ column-basics 1,592/1,757; text-column 2,471/2,317; text-formatting 1,883/1,864; relationship-columns 1,540/1,600; icon-column 1,561/1,425; progress-column 1,342/1,276; image-column 1,095/1,304; color-column 485/507; toggle-column 651/550; checkbox-column 391/431; select-column 1,402/1,248; text-input-column 970/1,017; _Filters:_ filter-basics 550/728; ternary-filter 745/804; select-filter 2,012/2,057; date-filter 455/524; trashed-filter 295/401; query-filter 756/774; query-builder 1,303/1,218
- `infolists` (Infolists, 10,872/11,279): index 457/596; entry-basics 1,838/2,082; text-entry 3,708/3,577; icon-entry 1,015/947; progress-entry 940/946; image-entry 907/1,061; color-entry 282/325; code-entry 263/286; key-value-entry 369/379; repeatable-entry 1,093/1,080
- `actions` (Actions, 10,743/12,753): index 363/505; _Guides:_ write-an-action 645/1,170; placing-actions 912/866; modals 1,014/1,024; confirmation 486/526; results 504/567; optimistic 644/885; bulk-actions 615/782; queued-actions 1,335/1,385; undo 558/776; url-actions 531/660; rate-limits 325/432; key-bindings 556/703; _Reference:_ built-in-actions 674/724; reference 1,581/1,748
- `widgets` (Dashboards and widgets, 7,471/8,235): index 387/424; _Guides:_ dashboards 1,027/1,074; write-a-widget 875/972; _Reference:_ stats 2,674/2,857; charts 1,771/1,871; table-widgets 737/1,037
- `notifications` (Notifications, 2,864/3,961): index 389/426; _Guides:_ toasts 360/658; database 795/1,144; broadcast 430/639; _Reference:_ reference 890/1,094

**Connect people and clients**

- `users-and-access` (Users and access, 10,021/11,386): index 345/564; _Guides:_ panel-access 364/478; login 813/1,015; password-reset 494/685; email-verification 342/575; customize-auth-pages 647/691; registration 525/645; profile 765/752; email-change 445/476; social-login 554/693; mfa 1,746/1,810; password-confirmation 583/673; impersonation 433/411; guest-access 458/510; _Reference:_ policies 1,507/1,408
- `tenancy` (Tenancy, 2,833/2,789): index 337/358; set-up 605/569; ownership 642/705; tenant-pages 449/450; domains 406/321; billing 394/386
- `realtime` (Realtime and collaboration, 3,749/4,503): index 348/493; set-up 724/814; live-data 874/1,197; presence 422/414; collaborative-editing 527/685; discussions 854/900
- `integrations` (APIs and AI, 13,050/13,519): index 474/477; access 1,635/1,707; oauth 1,522/1,563; enterprise 730/713; resource-access 1,047/1,098; mcp-server 1,153/1,153; http-api 2,017/2,385; assistant 2,016/2,041; screens 1,449/1,434; providers 1,007/948

**Extend**

- `extending` (Extending Halogen, 10,820/11,814): index 332/385; _Guides:_ custom-components 3,189/3,235; custom-elements 503/620; render-hooks 515/914; themes 1,512/1,614; renderer-integration 1,037/1,235; generators 1,760/1,705; _Reference:_ asset-modules 1,972/2,106
- `plugins` (Plugins, 11,505/12,737): index 431/858; _Guides:_ install 468/762; build 1,372/2,378; publish 4,870/4,124; _Reference:_ reference 4,364/4,615

**Verify and operate**

- `testing` (Testing, 19,207/21,737): index 386/585; _Guides:_ set-up 738/875; smoke-tests 493/623; resources 1,060/859; forms 1,099/1,013; tables 633/956; actions 991/1,320; authorization 389/520; pages-and-widgets 698/1,257; events-and-notifications 634/682; accounts 911/863; exports-and-imports 586/821; extensions 1,385/1,357; tenancy 421/622; mcp 550/578; http-api 913/797; assistant 825/832; browser-tests 652/548; _Reference:_ reference 5,843/6,629
- `deployment` (Deployment and operations, 11,851/12,445): index 257/260; _Guides:_ deployment 2,310/2,331; doctor 2,341/2,588; workers 1,240/1,203; files 718/722; realtime 512/615; performance 1,027/1,029; server-rendering 1,153/1,252; observability 689/788; csp 645/710; _Reference:_ checklist 959/947

**Look up and maintain**

- `reference` (Server reference, 27,695/32,356): index 212/368; _Guides:_ contributing 1,905/2,204; _Reference:_ server-api 2,193/2,152; commands 3,147/3,346; configuration 888/693; optional-features 552/677; databases 1,393/1,363; events 1,897/1,827; routes 993/1,017; filament-map 3,389/3,606; _Diagnostics:_ boot-errors 379/421; boot-configuration 3,371/4,315; boot-resources 3,517/4,867; boot-forms 733/1,400; boot-tables 2,263/3,039; boot-actions 361/450; compile-errors 502/611
- `upgrade` (Upgrade guides, 26,468/12,163): index 452/540; 0-5 5,247/5,481; 0-4 9,883/6,142; 0-3 6,684/-; 0-2 4,202/-

**Shared**

- `shared` (58,103): index 399; _Wire contract:_ schema 1,076; pages 6,303; records 643; query 800; routes 3,497; flash-and-errors 712; uploads 670; broadcasts 1,065; expressions 604; catalog 865; icons 1,509; _Frontend reference:_ renderer-contract 2,971; element-contract 1,590; asset-module-contract 1,625; render-hook-places 1,326; javascript-core 4,014; javascript-react 1,619; css-hooks 1,402; design-tokens 2,096; keyboard-shortcuts 905; accessibility 600; _Frontend guides:_ custom-components 1,445; custom-elements 1,374; custom-pages 481; themes 1,353; write-a-renderer 2,027; frontend-conformance 1,874; _Client protocols:_ ai-tools 2,469; http-api 2,974; assistant-protocol 1,706; connect-clients 772; _Project:_ glossary 2,289; support-policy 1,778; changelog 379; contributing 620; security-policy 271

## 2. Where the words go

### By page type

Types are derived, since front matter only has `tutorial`, `how-to`, `explanation` and `reference`:

- **tutorial, concepts, upgrade, testing, plugins:** every page of that section, its landing included.
- **landing:** a section's `index`.
- **feature page:** one builder's page: the Fields, Columns and Filters groups, every infolist entry, the layout components, the widget kinds. `column-basics`, `filter-basics`, `entry-basics` and `text-formatting` count as reference.
- **reference:** any other `type: reference` page, Shared's included.
- **guide:** every other page (how-to and the explanations outside `concepts`).

| Type         | Rust pages | Rust words | Go pages | Go words | Shared pages | Shared words | Total words | Share | Avg words/page |
| ------------ | ---------- | ---------- | -------- | -------- | ------------ | ------------ | ----------- | ----- | -------------- |
| guide        | 138        | 121,262    | 138      | 134,377  | 8            | 9,946        | 265,585     | 36.8% | 935            |
| reference    | 33         | 52,200     | 33       | 58,816   | 27           | 47,158       | 158,174     | 21.9% | 1,701          |
| feature page | 58         | 70,754     | 58       | 72,806   | 0            | 0            | 143,560     | 19.9% | 1,238          |
| testing      | 19         | 19,207     | 19       | 21,737   | 0            | 0            | 40,944      | 5.7%  | 1,077          |
| upgrade      | 5          | 26,468     | 3        | 12,163   | 0            | 0            | 38,631      | 5.3%  | 4,829          |
| concepts     | 9          | 12,201     | 9        | 12,664   | 1            | 600          | 25,465      | 3.5%  | 1,340          |
| plugins      | 5          | 11,505     | 5        | 12,737   | 0            | 0            | 24,242      | 3.4%  | 2,424          |
| landing      | 18         | 6,699      | 18       | 8,061    | 1            | 399          | 15,159      | 2.1%  | 410            |
| tutorial     | 11         | 5,577      | 11       | 4,989    | 0            | 0            | 10,566      | 1.5%  | 480            |

### What a page is made of

|                                        | Rust          | Go                           | Shared       |
| -------------------------------------- | ------------- | ---------------------------- | ------------ |
| Body words                             | 325,873       | 338,350                      | 58,103       |
| In tables (pipes left out)             | 44,020 (15%)  | 44,173 (14%)                 | 17,480 (35%) |
| In fences (commands, output, JSON, TS) | 15,213        | 16,679                       | 2,410        |
| Includes of Shop samples               | 1,505         | 1,429                        | 0            |
| Live previews                          | 394           | 0 (drawn from Rust's scenes) | 0            |
| H2 / H3 headings                       | 2,386 / 1,242 | 2,302 / 1,213                | 290 / 52     |
| Custom anchors `[#id]`                 | 1,054         | 1,037                        |              |

Template sections, summed over all pages (fences left out):

| H2                                           | Rust pages | Rust words | Go pages | Go words |
| -------------------------------------------- | ---------- | ---------- | -------- | -------- |
| Opening paragraph (before the first H2)      | 296        | 10,860     | 294      | 11,594   |
| Options (the option index table and its H3s) | 66         | 15,311     | 66       | 16,786   |
| Usage                                        | 68         | 8,115      | 68       | 9,039    |
| See also                                     | 284        | 6,207      | 282      | 6,494    |
| Testing                                      | 73         | 3,463      | 73       | 4,160    |
| Why it works this way                        | 32         | 2,478      | 32       | 3,408    |
| Troubleshooting                              | 26         | 2,254      | 26       | 2,517    |

`See also` repeats the front matter's `related` list (3,174 entries in all). `Why it works this way` is mostly a Filament comparison that `coming-from-filament` and the site's `/compare` also make.

### Size of pages

| Words          | Rust pages | Go pages | Shared pages |
| -------------- | ---------- | -------- | ------------ |
| under 400      | 37         | 19       | 3            |
| 400 to 699     | 103        | 93       | 6            |
| 700 to 999     | 49         | 60       | 5            |
| 1,000 to 1,499 | 48         | 64       | 7            |
| 1,500 to 2,499 | 40         | 36       | 11           |
| 2,500 to 4,999 | 14         | 19       | 4            |
| 5,000 and more | 5          | 3        | 1            |

### The 40 longest pages

| #   | Page                                   | Words | Type         | Counterpart                                  |
| --- | -------------------------------------- | ----- | ------------ | -------------------------------------------- |
| 1   | `rust/upgrade/0-4.md`                  | 9,883 | upgrade      | `go/upgrade/0-4.md` 6,142                    |
| 2   | `rust/upgrade/0-3.md`                  | 6,684 | upgrade      | -                                            |
| 3   | `go/testing/reference.md`              | 6,629 | testing      | `rust/testing/reference.md` 5,843            |
| 4   | `shared/pages.md`                      | 6,303 | reference    | -                                            |
| 5   | `go/upgrade/0-4.md`                    | 6,142 | upgrade      | `rust/upgrade/0-4.md` 9,883                  |
| 6   | `rust/testing/reference.md`            | 5,843 | testing      | `go/testing/reference.md` 6,629              |
| 7   | `go/upgrade/0-5.md`                    | 5,481 | upgrade      | `rust/upgrade/0-5.md` 5,247                  |
| 8   | `rust/concepts/performance.md`         | 5,332 | concepts     | `go/concepts/performance.md` 4,463           |
| 9   | `rust/upgrade/0-5.md`                  | 5,247 | upgrade      | `go/upgrade/0-5.md` 5,481                    |
| 10  | `rust/plugins/publish.md`              | 4,870 | plugins      | `go/plugins/publish.md` 4,124                |
| 11  | `go/reference/boot-resources.md`       | 4,867 | reference    | `rust/reference/boot-resources.md` 3,517     |
| 12  | `go/plugins/reference.md`              | 4,615 | plugins      | `rust/plugins/reference.md` 4,364            |
| 13  | `go/concepts/performance.md`           | 4,463 | concepts     | `rust/concepts/performance.md` 5,332         |
| 14  | `rust/plugins/reference.md`            | 4,364 | plugins      | `go/plugins/reference.md` 4,615              |
| 15  | `go/reference/boot-configuration.md`   | 4,315 | reference    | `rust/reference/boot-configuration.md` 3,371 |
| 16  | `rust/upgrade/0-2.md`                  | 4,202 | upgrade      | -                                            |
| 17  | `go/plugins/publish.md`                | 4,124 | plugins      | `rust/plugins/publish.md` 4,870              |
| 18  | `shared/javascript-core.md`            | 4,014 | reference    | -                                            |
| 19  | `rust/infolists/text-entry.md`         | 3,708 | feature page | `go/infolists/text-entry.md` 3,577           |
| 20  | `go/reference/filament-map.md`         | 3,606 | reference    | `rust/reference/filament-map.md` 3,389       |
| 21  | `go/infolists/text-entry.md`           | 3,577 | feature page | `rust/infolists/text-entry.md` 3,708         |
| 22  | `rust/reference/boot-resources.md`     | 3,517 | reference    | `go/reference/boot-resources.md` 4,867       |
| 23  | `rust/forms/text-input.md`             | 3,513 | feature page | `go/forms/text-input.md` 3,508               |
| 24  | `go/forms/text-input.md`               | 3,508 | feature page | `rust/forms/text-input.md` 3,513             |
| 25  | `shared/routes.md`                     | 3,497 | reference    | -                                            |
| 26  | `rust/reference/filament-map.md`       | 3,389 | reference    | `go/reference/filament-map.md` 3,606         |
| 27  | `rust/reference/boot-configuration.md` | 3,371 | reference    | `go/reference/boot-configuration.md` 4,315   |
| 28  | `go/reference/commands.md`             | 3,346 | reference    | `rust/reference/commands.md` 3,147           |
| 29  | `go/extending/custom-components.md`    | 3,235 | guide        | `rust/extending/custom-components.md` 3,189  |
| 30  | `rust/extending/custom-components.md`  | 3,189 | guide        | `go/extending/custom-components.md` 3,235    |
| 31  | `rust/reference/commands.md`           | 3,147 | reference    | `go/reference/commands.md` 3,346             |
| 32  | `go/resources/definition.md`           | 3,077 | reference    | `rust/resources/definition.md` 2,920         |
| 33  | `go/reference/boot-tables.md`          | 3,039 | reference    | `rust/reference/boot-tables.md` 2,263        |
| 34  | `shared/http-api.md`                   | 2,974 | reference    | -                                            |
| 35  | `shared/renderer-contract.md`          | 2,971 | reference    | -                                            |
| 36  | `rust/resources/definition.md`         | 2,920 | reference    | `go/resources/definition.md` 3,077           |
| 37  | `go/forms/file-upload.md`              | 2,903 | feature page | `rust/forms/file-upload.md` 2,145            |
| 38  | `go/widgets/stats.md`                  | 2,857 | feature page | `rust/widgets/stats.md` 2,674                |
| 39  | `rust/forms/select.md`                 | 2,834 | feature page | `go/forms/select.md` 2,712                   |
| 40  | `go/forms/repeater.md`                 | 2,807 | feature page | `rust/forms/repeater.md` 2,782               |

Upgrade guides take 6 of the top 16. Rust's `0-4`, `0-3` and `0-2` and Go's `0-4` are historic and keep their samples in single frozen files (`samples/upgrade/*.rs`, `go/examples/shop/docs/upgrade/`). Leave them out of the rewrite: 26,911 words that nobody needs to read again.

## 3. Duplication

### 3.1 Across pages in one language

Verbatim repetition is small. 6,757 of 220,236 Rust prose words (3.1%, tables and link lists left out) sit in a 10-word run that another Rust page also has. Most of it is in a few pairs:

| Pair                                                                                       | Shared 10-word runs |
| ------------------------------------------------------------------------------------------ | ------------------- |
| `infolists/progress-entry` and `tables/progress-column`                                    | 159                 |
| `forms/checkbox-list` and `forms/radio`                                                    | 120                 |
| `infolists/text-entry` and `tables/text-formatting`                                        | 103                 |
| `forms/markdown-editor` and `forms/rich-editor`                                            | 68                  |
| `forms/radio` and `forms/toggle-buttons`                                                   | 41                  |
| `forms/radio` and `forms/select`                                                           | 37                  |
| `resources/exports` and `resources/imports`                                                | 18                  |
| the editable columns (`toggle`, `checkbox`, `select`, `text-input`, plus `color`, `image`) | 10 to 11 per pair   |

The larger cost is one subject explained again on each page that touches it. TF-IDF similarity (0 to 1) between pages, with the most telling clusters:

| Subject             | Pages (Rust words)                                                                                                                                                                                       | Similarity                                                  | What repeats                                                                                                                                            |
| ------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Performance         | `concepts/performance` (5,332), `deployment/performance` (1,027), `tables/large-tables` (1,406), part of `reference/databases`                                                                           | 0.23 to 0.32, and 0.42 for `tables/search` with `databases` | The same advice, with H2s in the same order on the two guides: index what lists sort, stop the count, search through an index, send less, cache widgets |
| Authorization       | `concepts/authorization`, `resources/authorization` (1,725), `users-and-access/policies` (1,507), `forms/field-authorization`, `testing/authorization`, plus `panel-access` and `guest-access`           | 0.46 for `resources/authorization` with `policies`          | The ability list and the denial outcomes                                                                                                                |
| Testing             | 73 `Testing` sections on feature pages, 17 testing guides, `testing/reference` (5,843)                                                                                                                   | 0.34 reference/forms                                        | A test sample per feature page, again per area, then the helper list that docs.rs has                                                                   |
| First steps         | `getting-started/installation`, `development`, `quickstart`, `tutorial/set-up`, `tutorial/products`, `tutorial/tests`                                                                                    | 0.25                                                        | Install, sign in, first resource, first test                                                                                                            |
| Columns and entries | progress 0.73, image 0.70, icon 0.62, text formatting with text entry 0.60, color 0.51, the key-value field with its entry 0.38                                                                          |                                                             | Each option of a column restated for its entry                                                                                                          |
| Choice fields       | `checkbox-list`, `radio`, `toggle-buttons`, `select`                                                                                                                                                     | 0.42 to 0.45                                                | Options, enums, descriptions, layout                                                                                                                    |
| Date fields         | `date-time-picker`, `date-range-picker`, `time-picker`                                                                                                                                                   | 0.60, 0.37                                                  | Bounds, seconds, time zones                                                                                                                             |
| Editors             | `rich-editor`, `markdown-editor`, `code-editor`                                                                                                                                                          | 0.48                                                        | Toolbar, attachments, stored format                                                                                                                     |
| Repeating data      | `repeater`, `builder`                                                                                                                                                                                    | 0.51                                                        | Items, ordering, limits                                                                                                                                 |
| Shortcuts           | `panels/command-palette`, `actions/key-bindings`, `shared/keyboard-shortcuts`                                                                                                                            | 0.50, 0.44, 0.38                                            | Key syntax and conflicts                                                                                                                                |
| Realtime set-up     | `realtime/set-up`, `deployment/realtime`                                                                                                                                                                 | 0.43                                                        | Broadcaster configuration                                                                                                                               |
| Deploying           | `deployment/deployment`, `deployment/checklist`, `deployment/doctor`, `tutorial/ship`                                                                                                                    | 0.40, 0.32, 0.23                                            | Build, environment, doctor, worker                                                                                                                      |
| Commands            | `extending/generators`, `reference/commands`                                                                                                                                                             | 0.39                                                        | The `make:halogen-*` flags                                                                                                                              |
| Soft deletes        | `resources/soft-deletes`, `tables/trashed-filter`                                                                                                                                                        | 0.42                                                        | The trash filter                                                                                                                                        |
| Navigation          | `panels/navigation`, `panels/clusters`                                                                                                                                                                   | 0.43                                                        | Groups, sort, badges                                                                                                                                    |
| Filament            | `getting-started/coming-from-filament`, `getting-started/alternatives`, `reference/filament-map`, the `Filament` column of `shared/glossary`, 32 `Why it works this way` sections, the site's `/compare` |                                                             | Halogen against Filament                                                                                                                                |
| Configuration       | `panels/configuration` (2,251), `resources/definition` (2,920), `reference/configuration`, `reference/optional-features`                                                                                 |                                                             | Defaults stated per option                                                                                                                              |

### 3.2 Rust against Go

Method: each page's prose, includes and fences left out, links reduced to their text and each inline code span replaced by one placeholder, so `max_length` and `MaxLength` compare equal. A Rust word counts as shared when it sits in a run of 8 or more words that the Go page also has.

- **134,808 of 289,272 Rust prose words (46.6%) are word for word in Go.**
- 14 pairs are 90% or more identical, 69 pairs 70% or more (84,640 Rust words), 65 pairs under 10%.
- Topic similarity, which also catches paraphrase: 113 pairs at 0.8 or more, 154 at 0.7 or more. `panels/breadcrumbs` is 3% verbatim but 0.60 similar: the Go page retells the Rust page.
- The 82 pages that the outline marks † (a Go procedure of its own) average 32% verbatim; the other 212 average 43%.

| Section            | Rust prose words | Same in Go (runs of 8+ words) | Share |
| ------------------ | ---------------- | ----------------------------- | ----- |
| `integrations`     | 12,643           | 9,528                         | 75%   |
| `pages`            | 2,733            | 1,874                         | 69%   |
| `widgets`          | 6,902            | 4,456                         | 65%   |
| `resources`        | 25,479           | 15,206                        | 60%   |
| `infolists`        | 9,605            | 5,487                         | 57%   |
| `tables`           | 30,867           | 17,460                        | 57%   |
| `deployment`       | 11,149           | 6,168                         | 55%   |
| `extending`        | 9,957            | 5,287                         | 53%   |
| `layouts`          | 6,667            | 3,472                         | 52%   |
| `forms`            | 42,963           | 21,058                        | 49%   |
| `plugins`          | 10,572           | 4,694                         | 44%   |
| `panels`           | 12,840           | 5,579                         | 43%   |
| `concepts`         | 11,888           | 5,010                         | 42%   |
| `actions`          | 10,175           | 4,114                         | 40%   |
| `realtime`         | 3,551            | 1,388                         | 39%   |
| `reference`        | 22,364           | 8,437                         | 38%   |
| `users-and-access` | 9,683            | 3,510                         | 36%   |
| `testing`          | 18,179           | 5,424                         | 30%   |
| `getting-started`  | 6,066            | 1,766                         | 29%   |
| `notifications`    | 2,589            | 611                           | 24%   |
| `upgrade`          | 14,335           | 3,171                         | 22%   |
| `tutorial`         | 5,361            | 832                           | 16%   |
| `tenancy`          | 2,704            | 276                           | 10%   |

Most identical (≥ 400 words): `tables/pagination` 100%, `concepts/three-doors` 99%, `integrations/index` 99%, `tables/large-tables` 98%, `integrations/assistant` 97%, `getting-started/example-apps` 95%, `deployment/performance` 95%, `deployment/checklist` 95%, `panels/layout` 95%, `integrations/enterprise` 94%, `integrations/mcp-server` 94%, `resources/lenses` 93%, `testing/assistant` 93%, `integrations/oauth` 90%.

Least identical: `tenancy/domains`, `testing/events-and-notifications`, `testing/smoke-tests`, `users-and-access/panel-access`, `reference/index` and `upgrade/index` at 0%, then `reference/optional-features`, `tenancy/billing`, `tenancy/index`, `reference/routes`, `panels/breadcrumbs`, `coming-from-filament`, `testing/browser-tests`, `testing/index`, `tables/editable-cells` at 2 to 3%. Some differ by design (installation, tests, deployment); others, such as `breadcrumbs` and `editable-cells`, say the same thing in other words.

Sharing prose with per-language code would need:

- **An amendment to D63.** It rejected "one tree with a Rust and a Go tab per sample" partly because "the Go half of most pages wouldn't exist until Go parity". `known-missing.json` is now empty, so that reason no longer holds. Its other reasons still stand: per-language URLs like laravel.com's, procedures that differ on the † pages, and `llms.txt` that never mixes two languages.
- **A source format.** For example one file per subject with `::include` lines for both Shops and a directive such as `:::rust` / `:::go` around language-only prose.
- **A site change.** `lib/source.ts` places each file in one area. A shared-prose file would need placing in both, as Shared is copied into each sidebar today, with a remark step that drops the other language's blocks.
- **Repository changes.** `docs_pages.rs` (mirror and include checks), `scripts/docs.mjs` (the dev MCP copy per language) and the skill.

Fumadocs' own tabs (`remarkCodeTab`) put both languages on one URL, which D63 rejected. Readers gain nothing from this: each already reads one language. Writers and reviewers would stop maintaining about 135k words twice.

### 3.3 Shared against the language pages

Verbatim overlap is at most 4% per Shared page (8-word runs). The top hits are lists of code spans, not copied prose: `ai-tools` 4%, `design-tokens` 3%, `asset-module-contract` 3% (with `extending/asset-modules`). So Shared does not repeat the language pages. What it does is split one subject across a server half and one or two browser halves:

| Subject         | Pages                                                                                                                                                  | Similarity                        |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------- |
| Custom elements | `extending/custom-elements` (503), `shared/custom-elements` (1,374), `shared/element-contract` (1,590)                                                 | 0.65 between the two Shared pages |
| Renderers       | `extending/renderer-integration` (1,037), `shared/renderer-contract` (2,971), `shared/write-a-renderer` (2,027), `shared/frontend-conformance` (1,874) | 0.50, 0.45                        |
| Asset modules   | `extending/asset-modules` (1,972), `shared/asset-module-contract` (1,625)                                                                              | 0.56                              |
| Themes          | `extending/themes` (1,512), `shared/themes` (1,353), `shared/design-tokens` (2,096), `shared/css-hooks` (1,402)                                        | 0.47, 0.32                        |
| HTTP API        | `integrations/http-api` (2,017), `shared/http-api` (2,974), `testing/http-api` (913)                                                                   | 0.48, 0.33                        |
| MCP             | `integrations/mcp-server`, `shared/ai-tools`, `shared/connect-clients`                                                                                 | 0.38, 0.34                        |
| Assistant       | `integrations/assistant`, `shared/assistant-protocol`                                                                                                  | 0.35                              |
| Icons           | `panels/icons` (1,278), `shared/icons` (1,509)                                                                                                         | 0.42                              |
| Contributing    | `reference/contributing` (1,905), `shared/contributing` (620)                                                                                          | 0.39                              |
| Support         | `getting-started/compatibility`, `shared/support-policy`, `shared/changelog`                                                                           | 0.35, 0.32                        |
| Shortcuts       | `actions/key-bindings`, `panels/command-palette`, `shared/keyboard-shortcuts`                                                                          | 0.44, 0.38                        |
| Broadcasts      | `realtime/set-up`, `shared/broadcasts`                                                                                                                 | 0.33                              |

## 4. Merge candidates

### 4.1 Draft map

Old slug on the right, the page that absorbs it on the left. Go follows Rust. Where a page absorbs others, it keeps its own slug to save redirects; a clearer new slug is fine where the old one now misleads (`tables/tabs` holding groups and summaries, `tables/icon-column` holding image, color and progress, `infolists/icon-entry` holding five entries). `pages.csv` has the target of every page in `draft_target`, and `scripts/proposal.py` has the map.

- **getting-started**: `coming-from-filament` ← `alternatives`; `index` ← `example-apps`; `installation` ← `compatibility`, `development`
- **tutorial**: `actions` ← `view-page`; `index` ← `getting-started/quickstart`, `set-up`; `orders` ← `customers`; `products` ← `roles`; `ship` ← `tests`
- **concepts**: `index` ← `request-lifecycle`
- **panels**: `branding` ← `colors`, `icons`, `layout`; `index` ← `errors`, `middleware`; `languages` ← `time-zones`; `navigation` ← `breadcrumbs`, `clusters`, `command-palette`, `user-menu`
- **resources**: `authorization` ← `scoping`; `exports` ← `imports`; `index` ← `create-a-resource`; `labels-and-urls` ← `reference/routes`, `linking`; `lifecycle-hooks` ← `replacing-writes`, `stale-saves`; `list-page` ← `create-page`, `edit-page`, `simple-resources`, `view-page`; `relation-managers` ← `nested-resources`; `soft-deletes` ← `tables/trashed-filter`
- **forms**: `checkbox-list` ← `radio`, `toggle-buttons`; `date-time-picker` ← `date-range-picker`, `time-picker`; `expressions` ← `dependent-options`, `live-fields`, `transforming-values`; `field-basics` ← `extra-inputs`, `form-actions`, `hidden`; `index` ← `form-state`; `relationship-select` ← `morph-to-select`, `tree-selects`; `repeater` ← `builder`; `rich-editor` ← `code-editor`, `markdown-editor`; `slider` ← `color-picker`; `tags-input` ← `key-value`; `text-input` ← `one-time-code-input`, `textarea`; `toggle` ← `checkbox`; `validation` ← `validation-rules`
- **layouts**: `index` ← `compose`, `fused-group`, `grid-and-flex`; `section-and-fieldset` ← `tabs`
- **tables**: `custom-data` ← `client-side`; `editable-cells` ← `checkbox-column`, `select-column`, `text-input-column`, `toggle-column`; `filter-basics` ← `date-filter`, `filter-layout`, `query-filter`, `ternary-filter`; `icon-column` ← `color-column`, `image-column`, `progress-column`; `layout` ← `empty-state`; `search` ← `pagination`, `sort`; `tabs` ← `grouping`, `summaries`; `text-column` ← `text-formatting`
- **infolists**: `icon-entry` ← `code-entry`, `color-entry`, `image-entry`, `key-value-entry`, `progress-entry`; `index` ← `entry-basics`
- **actions**: `index` ← `write-an-action`; `modals` ← `confirmation`; `placing-actions` ← `key-bindings`, `url-actions`; `queued-actions` ← `rate-limits`; `reference` ← `built-in-actions`; `results` ← `optimistic`, `undo`
- **widgets**: `dashboards` ← `resources/widgets`; `index` ← `write-a-widget`
- **notifications**: `index` ← `broadcast`, `reference`, `toasts`
- **users-and-access**: `index` ← `panel-access`; `login` ← `customize-auth-pages`, `email-verification`, `password-reset`, `registration`; `policies` ← `guest-access`; `profile` ← `email-change`, `password-confirmation`
- **tenancy**: `index` ← `set-up`; `tenant-pages` ← `domains`
- **realtime**: `collaborative-editing` ← `discussions`; `index` ← `deployment/realtime`, `set-up`; `live-data` ← `presence`
- **integrations**: `access` ← `enterprise`; `assistant` ← `providers`; `index` ← `concepts/three-doors`
- **extending**: `custom-components` ← `custom-elements`, `render-hooks`; `renderer-integration` ← `asset-modules`
- **plugins**: `index` ← `install`
- **testing**: `events-and-notifications` ← `accounts`, `tenancy`; `index` ← `set-up`; `mcp` ← `assistant`, `http-api`; `resources` ← `actions`, `authorization`, `exports-and-imports`, `forms`, `pages-and-widgets`, `tables`
- **deployment**: `index` ← `checklist`, `deployment`; `observability` ← `csp`; `performance` ← `concepts/performance`, `tables/large-tables`; `workers` ← `files`
- **reference**: `boot-errors` ← `boot-actions`, `boot-configuration`; `boot-forms` ← `boot-tables`; `commands` ← `extending/generators`; `configuration` ← `optional-features`
- **shared**: `ai-tools` ← `connect-clients`; `custom-components` ← `custom-pages`; `element-contract` ← `custom-elements`; `javascript-core` ← `javascript-react`; `records` ← `query`; `renderer-contract` ← `frontend-conformance`, `write-a-renderer`; `routes` ← `flash-and-errors`; `support-policy` ← `changelog`, `security-policy`; `themes` ← `css-hooks`, `design-tokens`

Sections left whole: `pages`, `integrations` apart from two merges, `upgrade`. The draft keeps every section's `index`, since the site and the language switch land on it.

Groups that read better as one page, with the reason:

- **One page per component family.** Choice fields (checkbox list, radio, toggle buttons), date fields, editors, repeater and builder, toggle and checkbox, text input with textarea and one-time code. Shared options get one H3 each instead of one per component: the 108 anchors that would collide on merged pages are exactly those shared options (`max_date`, `without_seconds`, `collapsible`, `min_items`, `toolbar_buttons`, `placeholder`, ...).
- **Columns and entries.** Image, color and progress columns with the icon column, and the matching entries together, each linking the other for the options they share. A bolder variant puts one display kind's column and entry on one page; it crosses the `tables` and `infolists` sections, their docs crates and their scene maps.
- **Editable columns into `editable-cells`.** Toggle, checkbox, select and text-input columns are the editable cells' components.
- **Filters into `filter-basics`.** Ternary, date and query filters are 455 to 756 words each, with filter layout beside them. `trashed-filter` goes to `resources/soft-deletes`. `select-filter` and `query-builder` stay.
- **Resource pages.** `create-page` (364), `edit-page` (598), `view-page` (510) and `simple-resources` (373) into `list-page`, renamed to something like `resource-pages`.
- **Account pages.** Password reset, email verification, registration and the custom auth pages into `login`; email change and password confirmation into `profile`.
- **Performance.** `concepts/performance`, `deployment/performance` and `tables/large-tables` into one page: 7,765 Rust words today, mostly the same advice.
- **Testing.** Keep `index`, `smoke-tests`, `resources`, `events-and-notifications`, `extensions`, `mcp`, `browser-tests` and `reference`. Move the per-area guides' samples into the feature pages' `Testing` sections, or the reverse; not both.
- **Boot diagnostics.** Seven pages into four (`boot-errors` with configuration and actions, `boot-resources`, `boot-forms` with tables, `compile-errors`). Go's `boot-resources` is already 4,867 words, so it stays alone.
- **Small sections.** `notifications` (5 pages, 2,864 words) into 2. `tenancy` (6, 2,833) into 4. `realtime` (6, 3,749) into 3, taking `deployment/realtime`.
- **Shared.** Custom elements into `element-contract`; `write-a-renderer` and `frontend-conformance` into `renderer-contract`; `css-hooks` and `design-tokens` into `themes`; `query` into `records`; `flash-and-errors` into `routes`; `javascript-react` into `javascript-core`; `changelog` and `security-policy` into `support-policy`; `connect-clients` into `ai-tools`; `custom-pages` into `custom-components`.
- **Getting started.** `alternatives` overlaps the site's `/compare`; fold it into `coming-from-filament`. `quickstart` repeats the tutorial's first chapters; fold it into the tutorial's start.

### 4.2 Reference pages that could become tables or API links

Share of a page's words that sit in tables (pipes and separator rows left out), and the links to docs.rs or pkg.go.dev it already has. 18 Rust and Shared pages (29 counting Go) are 40% or more tables.

| Page                                                                            | Rust words               | In tables | API links    | Suggestion                                                                                       |
| ------------------------------------------------------------------------------- | ------------------------ | --------- | ------------ | ------------------------------------------------------------------------------------------------ |
| `testing/reference`                                                             | 5,843 (Go 6,629)         | 76%       | 414 (Go 287) | One table per helper family, name and one line, linking `halogen::testing` and `halogentest`     |
| `shared/pages`                                                                  | 6,303                    | 79%       | 0            | Link `contract/v1/*.schema.json` and `contract.gen.ts`; keep shared props and delivery modes     |
| `reference/filament-map`                                                        | 3,389                    | 83%       | 0            | Keep as a table: `/llms.txt` lists it for agents                                                 |
| `shared/glossary`                                                               | 2,289                    | 86%       | 0            | Keep; drop the Filament column where `filament-map` has it                                       |
| `deployment/checklist`                                                          | 959                      | 80%       | 0            | Merge into `deployment/index` as its checklist                                                   |
| `panels/configuration`                                                          | 2,251                    | 73%       | 1            | Option, default, link; no prose                                                                  |
| `resources/definition`                                                          | 2,920                    | 19%       | 0            | Same: today it explains each option in prose                                                     |
| `forms/validation-rules`                                                        | 2,368                    | 59%       | 0            | Rule, arguments, message key; link Laravel's validation docs                                     |
| `reference/server-api`                                                          | 2,193                    | 59%       | 4            | Module or package, one line, link                                                                |
| `actions/reference` + `built-in-actions`                                        | 2,255                    | 53%, 36%  | 1            | One table                                                                                        |
| `reference/commands` + `extending/generators`                                   | 4,907                    | 41%, 24%  | 0            | Command, flags, one line                                                                         |
| `reference/events`                                                              | 1,897                    | 44%       | 0            | Event, payload type, link                                                                        |
| `reference/configuration` + `optional-features`                                 | 1,440                    | 55%, 46%  | 0            | One table                                                                                        |
| `users-and-access/policies`                                                     | 1,507                    | 36%       | 0            | Ability, arguments, where it's checked                                                           |
| `shared/javascript-core` + `javascript-react`                                   | 5,633                    | 51%, 48%  | 0            | TypeDoc is the standard generator for both packages' entries; or a short index linking the types |
| `shared/routes`                                                                 | 3,497                    | 46%       | 0            | Endpoint table only                                                                              |
| `shared/render-hook-places`, `design-tokens`, `css-hooks`, `keyboard-shortcuts` | 1,326, 2,096, 1,402, 905 | 36 to 50% | 0            | Keep the tables, drop the prose around them                                                      |
| `field-basics`, `column-basics`, `entry-basics`, `filter-basics`                | 2,187, 1,592, 1,838, 550 | 9 to 18%  | 3 to 28      | Shared options as one table each, linking the trait or interface                                 |
| `plugins/reference`                                                             | 4,364 (Go 4,615)         | 19%       | 3            | Table of registration points; prose goes to `build`                                              |

On component pages, keep the `Options` table as the index of every setter, with its method linked to docs.rs or pkg.go.dev, and keep an H3 only where the API doc can't say it: a preview, a rejection, an interaction between options. That keeps every API findable on the page, in site search and in the dev server's `search-docs`, which scores a word 6 in a page's path or title, 4 in a heading and up to 3 in the text. An absorbed component therefore needs an H2 named for it, or it ranks below pages that carry its name in their title.

### 4.3 What the draft gives

|                         | Now     | Draft                                                   |
| ----------------------- | ------- | ------------------------------------------------------- |
| Rust pages              | 296     | 156                                                     |
| Go pages                | 294     | 154                                                     |
| Shared pages            | 37      | 25                                                      |
| Files                   | 627     | 335                                                     |
| Body words, merged only | 722,326 | 722,326 less repeated intros and `See also`             |
| Body words with caps    | 722,326 | about 414,000 (Rust 195,777, Go 184,693, Shared 33,413) |

Caps used per merged page, the largest of its parts' types: landing 400, guide and concepts 1,000, feature page 1,400, tutorial and testing 1,200, plugins 1,500, reference 1,800, upgrade unchanged. They are below the skill's current ranges (how-to 400 to 1,500, component reference 800 to 3,000), which would need lowering.

## 5. Constraints a restructure must keep

### 5.1 Checks in the Halogen repository

`rust/examples/shop/tests/docs_pages.rs` (1,145 lines, run by CI's `docs` job). After D88 (2026-12-21) it keeps page parity, `meta.json`, front matter, includes and links, and dropped the headings' order across languages, the outline and the coverage map's rows.

| Test                                                | What a move must keep                                                                                                                                                                                                                                                                                                    |
| --------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `every_folder_lists_its_pages_in_its_meta_json`     | Each folder's `meta.json` has a `title` and lists each page and subfolder of that folder once, by bare name (no `/`, `.`, `[` or `!`); separators such as `---Guides---` are allowed                                                                                                                                     |
| `every_page_has_its_front_matter`                   | `title`, `description`, `type`, `related`, `prerequisites`, `filament`, `roadmap` only; `related` and `prerequisites` resolve against the Rust pages (`shared/...` for Shared). 1,156 of 3,174 entries name a page the draft absorbs                                                                                     |
| `go_pages_mirror_rust_pages`                        | Go pages are a subset of Rust's with the same title and type; Go's `meta.json` is Rust's filtered; every missing page is in `known-missing.json` except upgrade guides. Go can't have a page Rust lacks, so a section moves in both languages together, or Go's old pages are deleted and the new ones listed as missing |
| `the_pages_include_their_samples`                   | No `rust` or `go` fence; Shared has no include                                                                                                                                                                                                                                                                           |
| `rust_includes_name_regions_of_shop`                | Each include names `<page>/<name>`, where `<page>` is the including page's path; `meta` holds only `title` and `preview`                                                                                                                                                                                                 |
| `every_region_of_shop_is_included_by_its_page`      | No orphan region in Rust Shop: delete a region's markers with its last include                                                                                                                                                                                                                                           |
| `every_test_sample_is_in_a_test_target`             | Test regions live under a crate's `tests/`                                                                                                                                                                                                                                                                               |
| `go_includes_name_regions_their_rust_page_includes` | A Go region's ID must be one its same-named Rust page includes                                                                                                                                                                                                                                                           |
| `quoted_errors_are_the_compilers`                   | A `text` block after a rejected sample matches its `.stderr` (19 compile-fail cases, under `tests/compile_fail/<section>/<page>/`)                                                                                                                                                                                       |
| `every_preview_has_its_scene`                       | `preview` only in `PREVIEWED` sections (`forms`, `layouts`, `tables`, `infolists`, `actions`, `widgets`, `resources`, `notifications`), only on a library sample, with `conformance/previews/<region>.json`                                                                                                              |
| `the_links_and_anchors_resolve`                     | Relative links and anchors in all pages, the root README, both Shops' READMEs, those of `rust/halogen` and `rust/halogen-react`, and the demo's README, whose coverage map has 647 docs links                                                                                                                            |

Sample homes and scenes that follow a page's path:

- **Regions:** 1,509 in Rust Shop, 1,417 in Go Shop. 1,505 Rust and 1,429 Go includes. The draft renames 570 and 559.
- **Rust docs crates:** 28 sample crates plus `docs/previews`. Each holds `src/<page>.rs` and `tests/samples/<page>.rs` declared in `lib.rs` and `tests/samples/main.rs`. Each crate stays under about 20 `#[halogen::resource]` expansions. Cross-crate moves in the draft: `tables/trashed-filter` to `resources-data`, `resources/widgets` to `widgets`, `reference/routes` to `resources-structure`, the editable columns from `tables-columns` to `tables`, `extending/generators` to `reference`, `deployment/realtime` to `realtime`, `getting-started/quickstart` to `tutorial`.
- **Go sample dirs:** `go/examples/shop/docs/<section>/<page>/`, 799 files with regions (48 more in the Shop's own code).
- **Frozen scenes:** 394 in `conformance/previews/<region>.json`; the draft renames 145. Each also appears in the Rust scene maps (`docs/previews/tests/<section>.rs`, with separate targets for `tables_text_column`, `tables_text_formatting`, `infolists_text_entry`, which the draft merges) and Go's (`go/examples/shop/tests/scenes/*_test.go`, which fails on a region with a scene and no entry).
- **Anchors:** 1,054 custom `[#id]` anchors in Rust, 1,037 in Go. Merged pages would hold 108 colliding anchor names.
- **In-docs links:** 7,515 relative page links; 2,909 point at absorbed pages, 418 of them with a fragment.

Other files that name pages:

- **Dev MCP.** `conformance/dev-mcp/cases.json` searches for "soft delete" and reads `resources/soft-deletes` against the real docs (kept by the draft). `server.json` gives `forms/text-input`, `shared/glossary` and `shared/schema` as examples (kept). `search.json` is a synthetic fixture with its own `pages`, independent of the real slugs. Its rule scores a word 6 in a page's path or title, 4 in a heading and up to 3 for its count in the text. `scripts/docs.mjs` rebuilds `docs.json` per language from `meta.json` order (a CI copy, 4.1 MB each, shipped in the `halogen` crate and the Go module, read through `laravel::embed!` and Go's embed behind the dev server's feature and build tag); page IDs are the paths.
- **Site test.** `tests/remark-previews.test.mjs` builds previews from the regions `forms/text-input/1`, `/3` and `/7`. Keep those IDs or change the test with the move.
- **CI.** `.github/workflows/full.yml` remaps `https://halogenhq.dev/rust/docs/0.x/upgrade/<n>` to the files for lychee, and its comments name `getting-started/installation` and `users-and-access/email-verification`.
- **Skills.** `writing-halogen-docs` (`outline.md`, the sample-homes and docs-crates tables, `PREVIEWED`); `testing-halogen` names `testing/reference.md` in both languages; `halogen-frontend/references/design-system.md` calls `design-tokens.md` and `css-hooks.md` the design system's public pages; `writing-halogen-rust-packages` and `writing-halogen-go-packages` name `upgrade/0-5.md#token-panel`, `ai-tools.md` and `assistant-protocol.md`.
- **Not checked:** about 150 mentions in `roadmap/` go stale silently.

### 5.2 Links into the docs from outside `docs/`

| Source                                                                                       | Links | Targets                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| -------------------------------------------------------------------------------------------- | ----- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `rust/halogen-macros/src/lib.rs` (on docs.rs)                                                | 13    | `resources`, `resources/definition`, `record-stores`, `relation-managers`, `activity-log`, `tables/saved-views`, `pages/schema-pages`, `notifications/database`, `realtime/collaborative-editing`, `realtime/discussions`, `integrations/access`, `oauth`, `assistant`                                                                                                                                                                                                |
| `rust/halogen/src/lib.rs`, `hooks.rs`; `halogen-react`, `halogen-schema` `lib.rs`            | 8     | `installation`, `quickstart`, `support-policy`, `lifecycle-hooks`, `record-stores`, `relation-managers`, `shared/schema`                                                                                                                                                                                                                                                                                                                                              |
| Doctor and boot errors (3), and the two doctor tests that assert them                        | 5     | `rust/docs/0.x/upgrade/0-5#token-panel` (`rust/halogen/src/console/doctor.rs`), `go/docs/0.x/upgrade/0-5#token-panel` (`go/ai_access.go`), `go/docs/0.x/upgrade/0-4#plugin-boot` (`go/plugin_extensions.go`)                                                                                                                                                                                                                                                          |
| `go/halogen.go` package doc (on pkg.go.dev)                                                  | 1     | `go/docs/0.x/getting-started/installation`                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `CHANGELOG.md`                                                                               | 24    | Upgrade guides with anchors, plus `http-api#serve-a-resource-without-pages`, `resources/authorization#list-the-abilities-that-the-panel-checks`, `users-and-access/mfa#sign-in-with-a-passkey`, `forms/file-upload#without_deleting_files_with_record`, `panels/icons#icon-sets`, `tables/progress-column`, `resources/lenses`, `translatable-fields`, `resource-access`, `assistant`, `plugins/build`, Go `coding-agents`, `installation`, `reference/configuration` |
| `README.md`, `SECURITY.md`, `.github/CONTRIBUTING.md`, `go/README.md`, crate and npm READMEs | 38    | Installation, quickstart, tutorial, compatibility (both languages), Go `server-api`, `concepts/security`, `schema-and-renderers`, `forms`, `tables`, `upgrade`, `forms/select#enum_options`, `support-policy#laravel-versions`, `shared/contributing`, the Shared frontend pages                                                                                                                                                                                      |
| Site blog (`content/blog/*.mdx`)                                                             | 23    | One to six per release post, `/rust/docs/0.x/...` and `/go/docs/0.x/...`                                                                                                                                                                                                                                                                                                                                                                                              |
| Site data and routes                                                                         | 16    | `data/compare.ts` (13 `rustDocs(...)` and one Shared link), `/llms.txt` (`reference/filament-map`), the directory page (`plugins/build`)                                                                                                                                                                                                                                                                                                                              |
| `halogenhq/plugins` `built-in.toml`                                                          | 27    | `docs` slugs, rendered as `/<language>/docs/0.x/<docs>` on the directory                                                                                                                                                                                                                                                                                                                                                                                              |
| Plugin READMEs                                                                               | 5     | `halogen-backup` (`notifications/database`, `resources/activity-log`), `halogen-translatable` (`forms/translatable-fields`), `halogen-operations` (`resources/activity-log`)                                                                                                                                                                                                                                                                                          |

The draft moves 19 of the linked slugs:

- **Blog:** `integrations/providers`, `concepts/performance`, `tables/summaries`, `realtime/discussions`, `getting-started/quickstart`.
- **Site data:** `getting-started/compatibility`, `resources/stale-saves`, `deployment/csp`, `getting-started/development`.
- **`built-in.toml`:** `realtime/discussions`, `realtime/presence`, `resources/imports`, `panels/command-palette`, `actions/undo`, `forms/markdown-editor`, `forms/code-editor`.
- **Repository:** `getting-started/compatibility` (both languages), `quickstart`, `panels/icons#icon-sets` and `tables/progress-column` (CHANGELOG), `realtime/discussions` (published in the `halogen-macros` 0.5 docs), `shared/frontend-conformance`, `shared/javascript-react`. Published crate docs and old blog posts can't be edited, so their `0.x` URLs need redirects for good.

### 5.3 How the site builds the nav, URLs, versions and languages

- **Export.** `output: 'export'` in `next.config.mjs`. `cf deploy out` serves `out/` as a Worker with static assets and no script (`cloudflare.config.ts`, `notFoundHandling: '404-page'`). Deployed by hand.
- **Checkouts.** `lib/checkouts.ts` maps `halogen-release` (tag, now `v0.5.0`) to `0.x` and `halogen` (`main`) to `main`. The build fails unless the release line matches `docsVersions[0]` in `lib/shared.ts`.
- **Tree.** `lib/source.ts` reads both checkouts' `docs/**` with Fumadocs (`meta.json` files only) and places each file at `<area>/<version>/<path>`, area being `rust`, `go` or `shared`. A plugin copies each version's Shared folder into each language's sidebar as "Shared".
- **URLs.** `/rust/docs/<version>/<section>/<page>`, `/go/docs/<version>/...`, `/docs/<version>/shared/<page>`. An `index.md` takes its folder's URL. `/rust/docs` and `/go/docs` are `<meta http-equiv="refresh">` pages, because "a static export has no redirects".
- **Links.** `lib/remark-halogen.ts` turns relative `.md` links into site URLs of the same version, and other repository files into GitHub links at the checkout's ref. It does not fail on a broken link; Halogen's docs test does.
- **Previews.** `lib/remark-previews.ts` fails the build on a `preview` without a scene in that version's `conformance/previews` or without a measured height. Each version draws from its own checkout, so renamed scenes on `main` never clash with `0.x`.
- **Switcher.** `components/docs-switcher.tsx` matches a page by its path in the other version or language and keeps the fragment. A moved page falls back to the version's index, or for a language to the section landing.
- **Search and agents.** Search is a static index per version and language (`/api/search/<version>/<language>`). `/llms.mdx/<language>/docs/<version>/<page>.md` serves each page's Markdown, and `llms.txt` and `llms-full.txt` list them.
- **Link check.** `npm run check:links` crawls `serve out`, which ignores `_redirects`, so blog and data links must point at live pages.
- **Timing.** A restructure merged to `main` reaches readers at `/<language>/docs/main/` after the next site deploy with the moved `halogen` submodule. `0.x` keeps today's tree until 0.6.0's tag moves `halogen-release`.

### 5.4 Redirects

Next.js lists Redirects, Rewrites, Headers and Proxy as unsupported with `output: 'export'`, so `next.config` can't do it. Cloudflare Workers static assets read a `_redirects` file at the root of the assets directory:

- **Pipeline.** `next build` copies `public/` into `out/`, and `cf deploy out` passes `out/` as the assets directory. `cf@1.0.0`, the version the site pins, reads `_redirects` there (`_redirects: c._redirects ?? read(join(c.directory, '_redirects'))`), keeps it and `_headers` out of the uploaded files, and sends it as the Worker's asset config.
- **Format.** `/<source> /<destination> [301|302|303|307|308]`, one per line, at most 1,000 characters a line. The destination may hold a fragment and a query. Splats `*` and `:placeholders` are supported.
- **Limits.** 2,000 static rules and 100 dynamic ones; static rules come first; the top match wins.
- **Precedence.** "Redirects are always followed, regardless of whether or not an asset matches the incoming request." So never write `/:lang/docs/:version/...` while `0.x` still serves the old page.

Plan:

1. Add `public/_redirects` to `halogenhq/website`, generated once from the map that the restructure records (the draft's is `scripts/proposal.py`) and committed. It is a data file, not a build step.
2. Ship rules for `main` with the site deploy that first moves `halogen` past the restructure:
   ```text
   /rust/docs/main/forms/textarea /rust/docs/main/forms/text-input#textarea 301
   /go/docs/main/forms/textarea /go/docs/main/forms/text-input#textarea 301
   /llms.mdx/rust/docs/main/forms/textarea.md /llms.mdx/rust/docs/main/forms/text-input.md 301
   /docs/main/shared/css-hooks /docs/main/shared/themes#css-hooks 301
   ```
3. Add the same rules for `0.x` in the deploy that moves `halogen-release` to 0.6.0. Keep them: docs.rs, blog posts and old READMEs point at `0.x` for good.
4. Point each rule at the absorbed page's own H2 anchor. A browser keeps the request's fragment only when the `Location` has none, so a rule without one would send `textarea#placeholder` to TextInput's placeholder.

Count for the draft: 140 Rust, 140 Go and 12 Shared URLs per version. That is 292 page rules, plus 292 `llms.mdx` rules, for 584 per version and 1,168 for both. This fits under 2,000 for one restructure; a second one would have to drop the `llms.mdx` rules. Check after the first deploy with `curl -sI https://halogenhq.dev/rust/docs/main/forms/textarea`. The version switcher's fallback is separate; it could read the same map if wanted.

## 6. Rewrite cost

Every page touched is rewritten from a blank file (`AGENTS.md`, Docs and skills), so the cost is the target pages to write, the source to read, and the mechanical renames.

| Section            | Pages now (Rust/Go)   | Draft pages     | Words to read (Rust+Go) | Regions (Rust/Go) | Frozen scenes | Regions renamed (Rust/Go) | Scenes renamed | Size         |
| ------------------ | --------------------- | --------------- | ----------------------- | ----------------- | ------------- | ------------------------- | -------------- | ------------ |
| `getting-started`  | 10/10                 | 5               | 12,941                  | 10/10             | 0             | 5/5                       | 0              | S            |
| `tutorial`         | 11/11                 | 6               | 10,566                  | 55/55             | 0             | 25/25                     | 0              | M            |
| `concepts`         | 9/9                   | 6               | 24,865                  | 10/8              | 0             | 1/1                       | 0              | M            |
| `panels`           | 16/16                 | 6               | 27,497                  | 60/60             | 0             | 32/32                     | 0              | M            |
| `resources`        | 26/26                 | 14              | 57,573                  | 116/114           | 11            | 40/39                     | 6              | L            |
| `pages`            | 3/3                   | 3               | 6,031                   | 10/10             | 0             | 0/0                       | 0              | S            |
| `forms`            | 40/40                 | 18              | 99,271                  | 372/364           | 156           | 128/126                   | 53             | L            |
| `layouts`          | 8/8                   | 4               | 14,778                  | 57/57             | 43            | 24/24                     | 18             | L            |
| `tables`           | 35/35                 | 15              | 69,875                  | 259/257           | 96            | 119/117                   | 40             | L            |
| `infolists`        | 10/10                 | 4               | 22,151                  | 97/91             | 50            | 43/39                     | 12             | L            |
| `actions`          | 15/15                 | 7               | 23,496                  | 46/46             | 10            | 23/23                     | 4              | M            |
| `widgets`          | 6/6                   | 5               | 15,706                  | 60/60             | 13            | 8/8                       | 0              | M            |
| `notifications`    | 5/5                   | 2               | 6,825                   | 34/34             | 15            | 22/22                     | 12             | S            |
| `users-and-access` | 15/15                 | 7               | 21,407                  | 52/49             | 0             | 30/29                     | 0              | M            |
| `tenancy`          | 6/6                   | 4               | 5,622                   | 16/16             | 0             | 6/6                       | 0              | S            |
| `realtime`         | 6/6                   | 3               | 8,252                   | 20/20             | 0             | 9/9                       | 0              | S            |
| `integrations`     | 10/10                 | 8               | 26,569                  | 26/24             | 0             | 3/3                       | 0              | M            |
| `extending`        | 8/8                   | 4               | 22,634                  | 25/23             | 0             | 10/10                     | 0              | M            |
| `plugins`          | 5/5                   | 4               | 24,242                  | 29/25             | 0             | 2/1                       | 0              | M            |
| `testing`          | 19/19                 | 8               | 40,944                  | 51/52             | 0             | 29/29                     | 0              | M            |
| `deployment`       | 11/11                 | 6               | 24,296                  | 18/18             | 0             | 9/9                       | 0              | M            |
| `reference`        | 17/17                 | 12              | 60,051                  | 11/11             | 0             | 2/2                       | 0              | L            |
| `upgrade`          | 5/3                   | 5               | 38,631                  | 75/13             | 0             | 0/0                       | 0              | frozen, skip |
| `shared`           | 37                    | 25              | 58,103                  | 0/0               | 0             | 0/0                       | 0              | L            |
| Total              | 296 + 37 Shared / 294 | 156 + 25 Shared | 722,326                 | 1,509/1,417       | 394           | 570/559                   | 145            |              |

Draft pages count Rust; Go has the same less the two Rust-only upgrade guides. Size is L at 50k words to read or 40 frozen scenes, M at 20k words or 40 regions, otherwise S.

Mechanical work, all scriptable from one old-to-new map:

| Item                                                                                                                            | Count                 |
| ------------------------------------------------------------------------------------------------------------------------------- | --------------------- |
| Rust region IDs renamed (markers, includes)                                                                                     | 570                   |
| Go region IDs renamed (markers, includes)                                                                                       | 559                   |
| Frozen scene files renamed, and their entries in both scene maps                                                                | 145                   |
| In-docs links retargeted (418 with a fragment to remap)                                                                         | 2,909                 |
| `related` and `prerequisites` entries                                                                                           | 1,156                 |
| Demo coverage-map links to moved pages, checked by the docs test                                                                | 246 of 647            |
| Rust sample modules and Go sample directories that follow their page's name                                                     | 140 pages each        |
| Docs-crate moves across crates                                                                                                  | 7 groups (5.1)        |
| `_redirects` rules                                                                                                              | 584 now, 584 at 0.6.0 |
| Outside edits: `built-in.toml` (7), site blog (5) and data (4), repository links (9), skills, `outline.md`, `full.yml` comments | about 30              |

Suggested order, one pull request per section with both languages, its samples, scenes, links and redirects map:

1. Small, sample-light sections (`notifications`, `tenancy`, `realtime`, `getting-started`, `deployment`, `reference`, `shared`).
2. Then `panels`, `users-and-access`, `actions`, `testing`, `extending`, `integrations`.
3. Last the previewed sections with most scenes (`layouts`, `infolists`, `tables`, `forms`, `resources`). Each needs `cargo test -p halogen-shop-docs-previews` and Go's `tests/scenes` on CI.
4. Upgrade guides are frozen; only links into them change.
