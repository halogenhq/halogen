# Panel Methods

Look up every method of the panel and the page that explains it.

## Introduction

You configure a panel by calling methods on it. The smallest one names who may enter and the package that draws its pages:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin');
    }
}
```

This page lists every method you may add. The first column of each table leads to the page that explains the method, with an example.

A method with a plural name, such as `pages` or `widgets`, takes a list. You may call it more than once. A few set a whole list instead, such as `locales`, so a second call replaces the first. An empty cell means that Halogen for Laravel PHP has no such method.

## Creating the panel

These methods name the panel and choose where it answers:

| Option | Method | Does |
|---|---|---|
| [Create](../panels/index.md#choosing-who-may-open-the-panel) | `Panel::make`, `accessFor` | Create a panel with the check that lets a user in. |
| [Name](../panels/index.md#multiple-panels) | `Panel::make` | Tell this panel from your others. |
| [Renderer](../customization/index.md#renderer-integration) | `renderer` | Choose the package that draws the pages. |
| [Path](../panels/index.md#changing-the-address) | `path` | Change the path. By default, it is `/` and the panel's ID, such as `/wholesale`. |
| [Domain](../production/deployment.md#giving-the-panel-its-own-domain) | `domain` | Answer on one host only. |
| [No pages](../panels/index.md#serving-a-panel-without-pages) | `withoutUi` | Serve only the API, the MCP server and the ready check. |
| [At the start](../panels/index.md#running-code-when-the-panel-starts) | `onBoot` | Run your code when the panel starts. |
| [At the cleanup](../plugins/build-a-plugin.md#deleting-old-rows) | `onPrune` | Delete old rows of your own. |

## Adding resources and pages

These methods decide what your team finds in the panel:

| Option | Method | Does |
|---|---|---|
| [Resources](../resources/index.md#registering-the-resource) | `resources` | Add the lists of your records. |
| [Every class of a directory](../panels/index.md#adding-pages-to-a-panel) | `discover` | Add the resources, pages and dashboards that a directory holds. |
| [Second copy](../resources/labels-and-urls.md#registering-the-same-resource-twice) | `resources` | Add a resource again with other settings. |
| [All resources](../resources/listing-records.md#extend-several-lists) | `resourcesUsing` | Add a column or an action to every list. |
| [Pages](../panels/index.md#adding-pages-to-a-panel) | `pages` | Add a page made of Halogen's components. |
| [Custom pages](../panels/custom-pages.md#custom-pages) | `pages` | Add a page that your own component draws. |
| [Shared pages](../panels/index.md#sharing-a-page-between-panels) | `pages` | Add a page with settings for this panel. |
| [Dashboards](../widgets/dashboards.md) | `pages` | Add a page of figures and charts. |
| [Widgets](../widgets/dashboards.md#panel-widgets) | `widgets` | Show a widget on the home dashboard. |
| [Dashboard layouts](../widgets/dashboards.md#layouts) | `dashboardLayouts` | Let each user arrange the dashboards. |
| [First page](../panels/index.md#choosing-the-first-page) | `homeUrl`, `homeUrlUsing` | Open another page than the dashboard. |
| [Plugins](../plugins/index.md#install) | `plugins` | Add what a plugin brings. |
| [Plugin settings](../plugins/index.md#changing-the-settings-of-a-plugin) | `plugins` | Add a plugin with settings of your own. |
| [Actions](../actions/index.md#adding-an-action-to-the-user-menu) | `userMenuItems` | Add an action that belongs to no page. |
| [Routes](../panels/index.md#adding-your-own-routes) | `routes`, `authenticatedRoutes` | Add routes, for everyone or for users who are logged in. |

## Handling requests

These methods change how the panel handles a request:

| Option | Method | Does |
|---|---|---|
| [Middleware](../panels/index.md#middleware) | `middleware` | Run your code around the panel's requests, except the ready check. |
| [After login](../panels/index.md#running-after-login) | `authMiddleware` | Run your code once the user is known. |
| [Errors](../panels/index.md#errors) | `errorNotification` | Change the message of a failed request. |
| [No error message](../panels/index.md#errors) | `withoutErrorNotifications` | Show the whole error page instead. |
| [Session lock](../production/deployment.md#waiting-for-another-request) | `sessionLock`, `sessionLockWait` | Choose how long one request holds the session, and how long the next one waits. Both are 10 seconds by default. |
| [No session lock](../production/deployment.md#waiting-for-another-request) | `withoutSessionLock` | Let requests of one session run at once. |
| [Server rendering](../production/performance.md#server-rendering) | `ssr` | Draw the first page on the server. |
| [Ready check](../production/health-checks.md#checking-a-server-before-it-gets-traffic) | `readinessRoute` | Answer `GET /admin/ready`, which says whether the server is ready. |

## Saving

These methods change what happens when your team saves:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\RedirectPage;

->resourceCreatePageRedirect(RedirectPage::Index)
->resourceEditPageRedirect(RedirectPage::Index);
```

Here, each save goes back to the list, and a save that fails halfway leaves nothing behind. Every save runs in a transaction, so that needs no method.

| Option | Method | Does |
|---|---|---|
| [Transactions](../resources/lifecycle-hooks.md#rolling-back-a-failed-write) | Always on | Undo a save when one of its hooks fails. |
| [After creating](../resources/creating-records.md#choosing-where-to-go-after-creation) | `resourceCreatePageRedirect` | Choose the page that opens next. |
| [After saving](../resources/editing-records.md#choosing-where-to-go-after-saving) | `resourceEditPageRedirect` | Choose the page that opens next. |
| [Unsaved changes](../forms/drafts-and-autosave.md#warning-before-leaving-a-form) | `withoutUnsavedChangesAlerts` | Leave a changed form without a question. |
| [Form defaults](../forms/fields.md#setting-panel-defaults) | `formDefaults` | Change how every form looks. |

## Files

These methods choose where uploads and exports go, and how much a user may upload:

```php title="app/Providers/AdminPanelProvider.php"
->maxPendingUploadBytes(64 * 1024 * 1024)
->filesDisk('local')
->exportsRetention(days: 2);
```

In this panel, nobody can download an export or the file of an action after two days, where the default is a week. The [cleanup](commands.md#halogenprune) then deletes the file.

| Option | Method | Does |
|---|---|---|
| [Disk](../production/queues-and-files.md#files) | `filesDisk` | Keep files on another disk. |
| [Public disk](../production/queues-and-files.md#files) | `allowPublicFilesDisk` | Accept a disk whose files anyone can open. |
| [Upload limit](../production/queues-and-files.md#limiting-uploads) | `maxPendingUploadBytes` | Limit the files a user uploads before saving. |
| [Exports](../production/queues-and-files.md#keeping-exports-longer) | `exportsRetention` | Choose how long exports, import files and the files of actions stay. |
| [Excel imports](../resources/importing.md#reading-excel-workbooks) | On by default | Read Excel files as well as CSV. |

## Logging in

These methods change the login page and the pages around it:

| Option | Method | Does |
|---|---|---|
| [Login form](../users/login.md#changing-the-login-form) | `login` | Use a login page of your own. |
| [No login page](../users/login.md#using-your-applications-login-page) | `withoutLogin` | Send users to your application's login page. |
| [No password](../users/login.md#logging-in-without-a-password) | `withoutPasswordLogin` | Leave out the password form. |
| [Username](../users/login.md#logging-in-with-a-username) | `loginField` | Log in with something else than an email address. |
| [Failed logins](../users/login.md#limit-failed-logins) | `loginRateLimit` | Limit the attempts. |
| [Least time](../users/login.md#make-every-attempt-take-as-long) | `timebox` | Set how long a password login or a request for a reset link takes at least. The default is 500 ms. |
| [Idle logout](../users/login.md#idle-timeout) | `idleTimeout` | Log out a user who does nothing for this long. There is no limit by default. |
| [Login lifetime](../users/login.md#login-lifetime) | `loginLifetime` | End a login after this long, however busy the user is. There is no limit by default. |
| [Show password](../users/login.md#hiding-what-is-typed) | `withoutRevealablePasswords` | Remove the button that shows a password. |
| [Password reset](../users/password-reset.md) | `passwordReset` | Send a link to users who forgot theirs. A reset [ends their tokens and connected apps](../users/password-reset.md#access-tokens-and-connected-apps). |
| [Reset forms](../users/password-reset.md#changing-the-forms) | `passwordResetPages` | Use forms of your own. |
| [Sign-up](../users/registration.md) | `registration` | Let people create an account. |
| [Email check](../users/registration.md#email-verification) | `emailVerification` | Ask users to confirm their address. |
| [Social login](../users/social-login.md) | `socialLogin` | Log in with Google, GitHub and others. |
| [Passkeys](../users/multi-factor-authentication.md#sign-in-with-a-passkey) | `passkeyLogin` | Log in without a password. |

## Accounts and permissions

These methods cover a user's own account and what they may do:

| Option | Method | Does |
|---|---|---|
| [Profile](../users/profile.md) | `profile` | Let users change their name and password. |
| [Email change](../users/profile.md#email-change) | `emailChangeVerification` | Confirm an address before it replaces the old one. |
| [Password check](../users/profile.md#changing-how-long-it-lasts) | `passwordConfirmation` | Choose how long a confirmed password lasts. |
| [Delete account](../users/profile.md#delete-the-account) | `accountDeletion`, `accountDeletionFor` | Let users delete their account, or let a policy decide. |
| [Before deleting](../users/profile.md#cleaning-up-first) | `onAccountDeletion` | Run your code before the account goes. |
| [Second factor](../users/multi-factor-authentication.md) | `multiFactorAuthentication` | Ask for a code after the password. |
| [Your own factor](../users/multi-factor-authentication.md#adding-the-factor-to-your-panel) | `multiFactorAuthentication` | Add another kind of second factor. |
| [Impersonation](../users/impersonation.md) | `impersonation` | Let an admin act as a colleague. |
| [Guests](../users/authorization.md#guest-access) | `guestAccess` | Open pages to people who haven't logged in. |
| [Before the policies](../users/authorization.md#answering-before-the-policies) | `authorizeUsing` | Answer a permission check yourself. |

## Security

These methods control what the browser may load and keep:

| Option | Method | Does |
|---|---|---|
| [Other addresses](../production/security.md#allowing-another-address) | `contentSecurityPolicy` | Load images, scripts or styles from another host. |
| [Disks](../production/security.md#allowing-the-files-of-a-disk) | `contentSecurityPolicyDisk` | Show the images, audio and video of a disk with an address of its own. |
| [Try it first](../production/security.md#trying-a-policy-first) | `contentSecurityPolicyReportOnly` | Report what would be refused without refusing it. |
| [Reports](../production/security.md#seeing-what-was-refused) | `contentSecurityPolicyReportTo`, `contentSecurityPolicyReportToPanel` | Send reports to a service, or to your own log. |
| [History](../production/security.md#protecting-the-browsers-history) | `withoutHistoryEncryption` | Keep pages in the browser's history as plain text. |

## Tenants

These methods set up a panel where each user works in [one of several stores](../users/tenancy.md):

| Option | Method | Does |
|---|---|---|
| [Tenant](../users/tenancy.md#set-up) | `tenant` | Choose the model that owns the records. |
| [Address](../users/tenancy.md#changing-the-address) | `tenant`, `tenantRoutePrefix` | Choose what a store's address looks like. |
| [Domain](../users/tenant-domains-and-billing.md#domains) | `tenantDomain` | Give each store a host of its own. |
| [Middleware](../users/tenancy.md#running-code-on-each-request) | `tenantMiddleware` | Run your code once the store is known. |
| [Menu](../users/tenant-domains-and-billing.md#the-tenant-menu) | `tenantMenuItems` | Add links to the store's menu. |
| [Hide the others](../users/tenant-domains-and-billing.md#hiding-the-other-stores) | `withoutTenantSwitcher`, `withoutTenantMenu` | Remove the list of stores, or the whole menu. |
| [Store pages](../users/tenant-domains-and-billing.md#adding-both-pages-to-the-panel) | `tenantRegistration`, `tenantProfile` | Let users open a store and edit it. |
| [Billing](../users/tenant-domains-and-billing.md#adding-a-billing-page) | `tenantBillingProvider`, `tenantBillingRouteSlug` | Add a billing page and choose its address. |
| [Subscription](../users/tenant-domains-and-billing.md#closing-the-panel-until-a-store-pays) | `requiresTenantSubscription` | Close the panel until a store pays. |

## Menu and layout

These methods arrange the menu and the parts around each page:

| Option | Method | Does |
|---|---|---|
| [Groups](../panels/navigation.md#declare-navigation-groups) | `navigationGroups` | Order the groups of the menu. |
| [Links](../panels/navigation.md#adding-your-own-links) | `navigationItems` | Add a link of your own. |
| [Whole menu](../panels/navigation.md#building-the-menu-for-each-user) | `navigationUsing` | Build the menu for each user. |
| [Menu at the top](../panels/navigation.md#showing-the-menu-at-the-top) | `topNavigation` | Move the menu above the page. |
| [No menu](../panels/navigation.md#hiding-the-menu) | `withoutNavigation` | Hide the menu. |
| [No top bar](../panels/navigation.md#hiding-the-top-bar) | `withoutTopbar` | Hide the bar above the page. |
| [No breadcrumbs](../panels/navigation.md#breadcrumbs) | `withoutBreadcrumbs` | Hide the path above each title. |
| [Cluster menu](../panels/navigation.md#placing-the-clusters-menu) | `subNavigationPosition` | Choose the side for the menu of a cluster. |
| [Sidebar](../panels/appearance.md#resizing-the-sidebar) | `sidebar` | Change its width and how it folds. |
| [User menu](../panels/navigation.md#user-menu) | `userMenuItems` | Add links under the user's name. |
| [Place of the user menu](../panels/navigation.md#moving-or-removing-the-menu) | `userMenuPosition` | Move the user menu or remove it. |
| [Name and picture](../panels/navigation.md#changing-the-name-and-picture) | `userNameUsing`, `userAvatarUsing` | Choose what the user menu shows. |
| [Width](../panels/appearance.md#limiting-the-width-of-pages) | `maxContentWidth`, `simplePageMaxContentWidth` | Limit the width of pages, or of the login page. |

## Appearance

These methods give the panel your own look:

| Option | Method | Does |
|---|---|---|
| [Name](../panels/appearance.md#setting-the-name-and-logo) | `brandName` | Change the name at the top. |
| [Logo](../panels/appearance.md#setting-the-name-and-logo) | `brandLogo`, `brandLogoHeight` | Show your logo in place of the name. |
| [Other logos](../panels/appearance.md#setting-the-name-and-logo) | `darkModeBrandLogo`, `brandLogoCollapsed` | Use another image in dark mode, or in a folded sidebar. |
| [Browser icons](../panels/appearance.md#setting-the-browser-and-home-screen-icons) | `favicon`, `touchIcon` | Choose the icon of the tab and the home screen. |
| [Installed app](../panels/appearance.md#installing-the-panel-as-an-app) | `manifest`, `themeColor` | Let users install the panel. |
| [Colors](../panels/appearance.md#colors) | `colors` | Change the main color and add others. |
| [Fonts](../panels/appearance.md#changing-the-fonts) | `font`, `monoFont`, `serifFont` | Use other fonts. |
| [Spacing](../panels/appearance.md#changing-the-spacing) | `density` | Fit more on the screen. |
| [First mode](../panels/appearance.md#light-and-dark-mode) | `defaultThemeMode` | Start in light or dark mode. |
| [No choice](../panels/appearance.md#light-and-dark-mode) | `withoutThemeSwitcher` | Take the choice of mode out of the user menu, for a panel in one mode. |
| [Environment](../panels/appearance.md#mark-the-environment) | `environmentIndicator`, `environmentIndicatorUsing` | Show that this isn't production. |
| [Icons](../panels/appearance.md#changing-icons) | `icon` | Replace the panel's own icons. |
| [Icon sets](../panels/appearance.md#icon-sets) | `iconSet` | Add drawings of your own. |
| [Stylesheet](../customization/themes.md#compiling-your-own-stylesheet) | `theme` | Load a stylesheet that you compile. |
| [Theme](../customization/themes.md#installing-a-theme) | `themePreset` | Load a theme from a package. |

## Your own components

These methods load the code you write for the browser:

| Option | Method | Does |
|---|---|---|
| [JavaScript](../customization/custom-components.md#registering-the-component) | `assetModules` | Load your components. |
| [CSS](../customization/custom-components.md#loading-a-stylesheet) | `stylesheet` | Load a stylesheet after the panel's. |
| [Render hooks](../customization/render-hooks.md#adding-the-component-to-the-panel) | `renderHooks` | Show a component in a place of the panel. |
| [Render hooks with data](../customization/render-hooks.md#loading-data-for-each-user) | `renderHooks` | Give the component data for each user. |

## Search

These methods change the command palette and its [search](../resources/global-search.md):

| Option | Method | Does |
|---|---|---|
| [No search](../panels/command-palette.md#turning-off-the-search) | `withoutGlobalSearch` | Turn the search off. |
| [Keys](../panels/command-palette.md#changing-the-keys) | `globalSearchKeyBindings` | Open the palette with other keys. |
| [Delay](../panels/command-palette.md#waiting-before-a-search) | `globalSearchDebounce` | Wait longer after the last key. |
| [Whole phrase](../panels/command-palette.md#choosing-what-is-found) | `withoutSplitGlobalSearchTerms` | Look for the typed text as one phrase. |
| [Other sources](../panels/command-palette.md#searching-somewhere-else) | `globalSearchProviders` | Search something that isn't a resource. |

## Languages

These methods choose the words and the formats:

| Option | Method | Does |
|---|---|---|
| [Language](../panels/languages.md) | `locale` | Choose the language of the panel. |
| [For each user](../panels/languages.md#deciding-the-language-yourself) | `localeUsing` | Decide the language in your code. |
| [Choice](../panels/languages.md#choosing) | `locales`, `onLocaleChanged` | Let users choose, and remember what they chose. |
| [Translations](../panels/languages.md#translations) | `translations` | Add a language or change single messages. |
| [Notifications and emails](../panels/languages.md#notifications) | The user model | Write to each user in their language. |
| [Time zone](../panels/languages.md#time-zones) | `timezone`, `timezoneUsing` | Show times in another zone. |
| [Numbers](../panels/languages.md#write-numbers-in-the-readers-locale) | `formattingLocale`, `formattingLocaleUsing` | Write numbers the way another country does. |
| [Your content](../panels/languages.md#naming-the-languages-of-your-content) | `contentLocale` | Name the languages your records are translated into. |
| [How it is stored](../forms/translatable-fields.md#write-a-driver) | `translationDriver` | Keep translations in a way of your own. |

## Notifications and live updates

These methods tell your team what happens:

| Option | Method | Does |
|---|---|---|
| [Toasts](../panels/notifications.md#moving-the-toasts) | `notificationsPosition` | Show messages in another corner. |
| [Bell](../panels/notifications.md#database) | `databaseNotifications` | Keep notifications in an inbox, also after they are read. |
| [Count](../panels/notifications.md#refreshing-the-count) | `databaseNotificationsPollingInterval`, `withoutDatabaseNotificationsPolling` | Choose how often the count is refreshed. |
| [Place of the bell](../panels/notifications.md#moving-the-bell) | `databaseNotificationsPosition` | Move the bell. |
| [Live updates](../panels/realtime.md#set-up) | `broadcasting` | Update open pages when a record changes. |

## Working together

These methods let your team share views, write together and see who did what:

| Option | Method | Does |
|---|---|---|
| [Saved views](../tables/tabs-and-saved-views.md#setting-up-the-store) | `savedViews` | Keep the filters and columns of a list. |
| [Activity log](../resources/activity-log.md#setting-up-the-log) | `activityLog` | Record each change. |
| [Activity page](../resources/activity-log.md#adding-the-activity-page) | `activityLogPageFor` | Show every change on one page. |
| [Activity export](../resources/activity-log.md#exporting-the-entries) | `activityLogExportFor` | Let people export that page. |
| [Old entries](../resources/activity-log.md#deleting-old-entries) | `activityLogRetention` | Delete entries after a time. |
| [Discussions](../panels/collaboration.md#set-up-discussions) | `discussions` | Let your team comment on records. |
| [Emails](../panels/collaboration.md#sending-an-email-too) | `discussionMail` | Email those who are mentioned. |
| [Mutes](../panels/collaboration.md#mute) | `discussionMutes` | Let people mute a thread and turn the emails off. |
| [Shared drafts](../panels/collaboration.md#setting-it-up) | `collaborationDrafts` | Let several people write in one field. |
| [Old drafts](../panels/collaboration.md#deleting-old-drafts) | `collaborationDraftRetention` | Delete drafts after a time. |

## AI and API

These methods open the panel to [AI apps and scripts](../ai-and-api/index.md):

| Option | Method | Does |
|---|---|---|
| [Tokens](../ai-and-api/access-tokens.md#setting-up-the-table) | `accessTokens` | Let users create access tokens. |
| [Connecting apps](../ai-and-api/oauth.md#setting-up-the-tables) | `oauth` | Let users connect an app by logging in. |
| [Apps that register](../ai-and-api/oauth.md#accepting-apps-that-register-themselves) | `dynamicClientRegistration` | Accept an app that registers itself. |
| [MCP server](../ai-and-api/mcp-server.md) | `mcp` | Let AI apps read and change records. |
| [HTTP API](../ai-and-api/http-api.md) | `api` | Let scripts read and change records. |
| [Assistant](../ai-and-api/assistant.md#setting-up-the-assistant) | `assistant` | Add a chat inside the panel. |
| [Conversations](../ai-and-api/assistant.md#creating-the-tables) | `assistant` | Keep the assistant's conversations. |
| [Saved screens](../ai-and-api/assistant-screens.md#saving-screens) | `screens` | Keep the screens it builds. |

## Reading a panel in your code

Your own code may ask the panel for what it holds. For example, a command may need the orders that one colleague can see. The `UserRecords` class reads them with that user's permissions, as the panel's own list does:

```php title="app/Reports/PendingOrders.php"
use App\Admin\OrderResource;
use App\Models\User;
use Halogen\Records\RecordValues;
use Halogen\Records\UserRecords;

final class PendingOrders
{
    /** @return list<string> The keys of the pending orders that the user may see. */
    public function for(User $user): array
    {
        $orders = UserRecords::of(OrderResource::class, $user, panel: 'admin');
        $page = $orders->list(tab: 'pending');

        return array_map(fn (RecordValues $order): string => $order->key, $page->records);
    }
}
```

This returns the first page of the pending orders. To read the next one, call `list` with only a `cursor`, the page's `next`.

Name the panel with `panel` in a command, a job or a webhook. Inside a panel you may leave it out. If the panel has tenants, make the call [inside the tenant](../users/tenancy.md#working-outside-a-request). For a [nested resource](../resources/nested-resources.md), give the parent record as `parent`.

`UserRecords` also has these methods. Every call asks the policy, follows the form's rules and runs your hooks:

| Option | Method | Does |
|---|---|---|
| List | `list` | Read a page of records, with a search, a sort and filters. |
| Read | `read` | Read one record by its key. |
| Save | `create`, `update` | Create or change a record. |
| Delete | `delete` | Delete a record. |
| Run | `run` | Run an action. |
| Try | `checkCreate`, `checkUpdate`, `checkDelete`, `checkRun` | Tell whether the call would work, without changing anything. |

A method takes the record or its key. `run` takes the class of an action and the records to run it on, as in `run(MarkAsShipped::class, [$order])`:

- The `outcomes` of its result say what happened to each record, with a `reason` for one that the action left out.
- A [queued action](../actions/queued-actions.md) gives you the ID of its `batch` instead, which you may follow with `Bus::findBatch`.

When a call can't go ahead, it throws the exception that Laravel would answer the page with:

| Exception | Thrown when |
|---|---|
| `ModelNotFoundException` | The user can't reach the record. |
| `AuthorizationException` | The policy refuses. |
| `HttpException` with the status 403 | The action is hidden or disabled on the record. |
| `ValidationException` | A value breaks a rule of the form, or the user can't change that field. |
| `ConflictHttpException` | The record changed after you read it. |

To check for a change, pass the `version` that `read` gave you to `update`, `delete` or `run`. Without it, the call goes ahead whatever another user saved in between.

`UserRecords` doesn't upload files, and doesn't run an action that asks for a password, shows a value once or downloads a file outside the queue.

### Looking up what a panel has

`CurrentPanel` tells your code [which panel is open](../panels/index.md#knowing-which-panel-is-open). For the rest, the panel hands a `PanelInfo` to the function that you [give to `onBoot`](../panels/index.md#running-code-when-the-panel-starts). A plugin gets the same object.

To list what the panel checks and ask about one user, use the `PanelAbilities` class. [Listing the names](../users/authorization.md#listing-the-names) shows it in use.

`PanelInfo` has these properties:

| Property | Holds |
|---|---|
| `id` | The ID of the panel. |
| `path` | Its path, without slashes around it. |
| `domain` | The host it answers on, or `null` if it answers on every host. |
| `guard` | The guard its users log in with. |
| `tenant` | The model of its tenants, or `null`. |
| `resources` | The classes of its resources, with those of its plugins. |
| `pages` | The classes of its pages. |
| `locale` | The language it starts in. |
| `locales` | The languages it has texts for. |
| `contentLocales` | The names of the [languages that its records are written in](../forms/translatable-fields.md), by their tags. |

To check that a panel starts, use `assertPanelBoots` [in a test](../testing/index.md#starting-the-panel).
