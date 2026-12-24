---
title: Testing Plugins & APIs
description: Test a plugin, the MCP server and the HTTP API, and script what the assistant's model answers.
type: how-to
related:
  - testing/index
  - plugins/build-a-plugin
  - ai-and-api/mcp-server
  - ai-and-api/http-api
  - ai-and-api/assistant
---

## Introduction

A plugin, a script or an AI client reaches your panel in its own way. Halogen has a helper for each, so you may test them without a browser or a real AI model.

The first test to write for a plugin is one line long. It checks that the plugin fits the panel:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/mod.rs#test-and-deploy/test-extensions/1]{meta='title="tests/stock_alerts_plugin.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/tests/stock_alerts_test.go#test-and-deploy/test-extensions/1]{meta='title="tests/stock_alerts_test.go"'}

::include[../../php/examples/shop/tests/Samples/StockAlertsPluginTest.php#test-and-deploy/test-extensions/1]{meta='title="tests/Feature/StockAlertsPluginTest.php"'}

It starts :rust[a panel]:go[a panel]:php[your `admin` panel] with the plugin and checks that its files were built for your version of Halogen. It also compares the values of the plugin's components with their schema files.

:::rust
This last check needs the [`contract-checks` feature](index.md#adding-the-helpers). It skips a component without a schema file.
:::

:::go
It skips a component without a schema file.
:::

:::php
The second value is the directory of these files. Leave it out if the plugin has no components of its own. The test fails if a component has no file there.
:::

## Testing a plugin

### Using a panel of your own

A plugin may need a certain panel, its settings or its tenants. Build this panel in the test:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/mod.rs#test-and-deploy/test-extensions/2]{meta='title="tests/maintenance_banner.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/tests/suppliers_test.go#test-and-deploy/test-extensions/2]{meta='title="tests/suppliers_test.go"'}

::include[../../php/examples/shop/docs/app/Testing/SuppliersPanelProvider.php#test-and-deploy/test-extensions/2]{meta='title="tests/SuppliersPanelProvider.php"'}

::include[../../php/examples/shop/tests/Samples/SuppliersPanelTest.php#test-and-deploy/test-extensions/2]{meta='title="tests/Feature/SuppliersPanelTest.php"'}

### Testing a plugin without an application

A plugin in [its own repository](../plugins/publish-a-plugin.md) has no application around it, so the test builds a small one:

::include[../../rust/examples/shop/tests/plugin_crate.rs#test-and-deploy/test-extensions/3]{meta='title="tests/common/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/module/maintenance_banner_test.go#test-and-deploy/test-extensions/3]{meta='title="maintenance_banner_test.go"'}

::include[../../php/examples/shop/docs/announcements/tests/TestCase.php#test-and-deploy/test-extensions/3]{meta='title="php/tests/TestCase.php"'}

::include[../../php/examples/shop/docs/announcements/tests/AdminPanelProvider.php#test-and-deploy/test-extensions/3]{meta='title="php/tests/AdminPanelProvider.php"'}

:::rust
The `plugin_app` helper needs the `database-sqlite` feature. Keep these tests in a file of their own, away from the login pages of an application.

`FixtureUser` is a user who may open the panel. If your plugin needs the bell, add `FixtureNotification` to the panel.
:::

:::go
If your plugin needs the bell, give the panel `FixtureNotifications()`, and add `FixtureMigrations` to your migrations.
:::

:::php
[Testbench](https://packages.tools/testbench) builds the application, and the list names the service providers that it starts. `make:halogen-plugin` writes both files for you.
:::

:::rust
If your plugin asks something of the user, such as who may publish, write a user type of your own:
:::

:::php
If your plugin asks something of the user, such as who may publish, write a user model of your own. The tests need no table for it:
:::

::include[../../rust/examples/shop/tests/plugin_crate.rs#test-and-deploy/test-extensions/tests-own-user]{meta='title="tests/announcements.rs"'}

::include[../../php/examples/shop/docs/announcements/tests/Colleague.php#test-and-deploy/test-extensions/tests-own-user]{meta='title="php/tests/Colleague.php"'}

::include[../../php/examples/shop/docs/announcements/tests/AnnouncementsTest.php#test-and-deploy/test-extensions/tests-own-user]{meta='title="php/tests/AnnouncementsTest.php"'}

### Testing a component

Your [custom component](../customization/custom-components.md) has a schema file, which describes the values it receives. This test compares them:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/mod.rs#test-and-deploy/test-extensions/4]{meta='title="tests/components.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/tests/components_test.go#test-and-deploy/test-extensions/4]{meta='title="tests/components_test.go"'}

::include[../../php/examples/shop/tests/Samples/StockStepperTest.php#test-and-deploy/test-extensions/4]{meta='title="tests/Feature/StockStepperTest.php"'}

:rust[This check needs the [`contract-checks` feature](index.md#adding-the-helpers). If a value is computed on each request, open the page that shows the component and check it there.]:go[If a value is computed on each request, open the page that shows the component and check it there.]:php[The test opens the page, so it also covers a value that you compute on each request.]

### Testing records of your own

A resource may read its records from [a store that you write](../resources/custom-data-sources.md), such as the rates of the carriers that your shop works with. Describe in the test what the store holds:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/mod.rs#test-and-deploy/test-extensions/6]{meta='title="tests/rate_cards.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/tests/rate_cards_test.go#test-and-deploy/test-extensions/6]{meta='title="tests/rate_cards_test.go"'}

::include[../../php/examples/shop/tests/Samples/RateCardsTest.php#test-and-deploy/test-extensions/6]{meta='title="tests/Feature/RateCardsTest.php"'}

:rust[Pass this description to `assert_store_conforms`.]:go[Pass this description to `AssertStoreConforms`.]:php[`assertStoreConforms` takes the store and this description.] It lists, searches and sorts the records, and checks each answer. The `outside` key belongs to a record that this user must never see.

If your store also saves records, add the values with :rust[`create` and `update`]:go[`Create` and `Update`]:php[`create` and `update`]. :rust[A store that refuses stale saves needs a test of its own for that.]:go[A store that refuses stale saves needs a test of its own for that.]:php[The test then also checks that a store with versions refuses a stale save.]

### Testing a renderer, a theme or icons

:::rust
If you wrote a renderer, check the files that it ships:
:::

:::go
If you wrote a renderer, check the files that it ships:
:::

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/mod.rs#test-and-deploy/test-extensions/7]{meta='title="tests/contract.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/tests/renderer_test.go#test-and-deploy/test-extensions/7]{meta='title="tests/renderer_test.go"'}

:::rust
This doesn't draw anything. The [renderer contract](../shared/renderer-contract.md) says how to test what the renderer shows.
:::

:::go
This doesn't draw anything. The [renderer contract](../shared/renderer-contract.md) says how to test what the renderer shows.
:::

For a [theme](../customization/themes.md#testing-the-theme), use :rust[`assert_theme_conforms`]:go[`AssertThemeConforms`]:php[`assertThemeConforms`]. For a set of icons, use :rust[`assert_icon_set_conforms`]:go[`AssertIconSetConforms`]:php[`assertIconSetConforms`]. :php[Pass it what you add to the panel, such as `PhosphorIcons::make()`.]

### Replacing a service

Some plugins bring a service that Halogen calls. Each has a fake, :rust[which you add to the panel of your test]:go[which you add to the panel of your test]:php[which takes the place of the real one in your test]. :go[For a panel that needs no real screen, use `NewFixtureRenderer`.]

**A search of your own.** Create it with an ID and a label, as in :rust[`FakeGlobalSearchProvider::new("help", "Help")`]:go[`NewFakeGlobalSearchProvider[models.User]("help", "Help")`]:php[`FakeGlobalSearchProvider::make('help', 'Help')`]. Then:

- Add what every search finds with :rust[`result`]:go[`Result`]:php[`result`], which takes a title and an address.:php[ Give the fake to Laravel with `$this->swap(HelpCenter::class, $help)`, where `HelpCenter` is the class that your panel names.]
- Search the panel:php[ with `$this->panel()->globalSearch('refund')`], and check the titles with :rust[`assert_global_search_provider_results`]:go[`AssertGlobalSearchProviderResults`]:php[`assertGlobalSearchProviderResults`].
- Check what was searched with :rust[`assert_searched`]:go[`AssertSearched`]:php[`assertSearched`] or :rust[`assert_nothing_searched`]:go[`AssertNothingSearched`]:php[`assertNothingSearched`]. To read every search, use :rust[`searches`]:go[`Searches`]:php[`searches`].

**The store of translated values.** Create :rust[`FakeTranslations::new()`]:go[`NewFakeTranslations()`]:php[`FakeTranslations::make()`] and name the translated columns with :rust[`translates`]:go[`Translates`]:php[`translates`]. If a value is missing in one language, :rust[`fallback`]:go[`Fallback`]:php[`fallback`] names the language to show instead.:php[ Give it to Laravel in the same way, in place of the class that you passed to `translationDriver`. Cast each column to an `array` on the model.]

**The company login of an AI client.** :rust[This one needs the `testing` feature. ]Create :rust[`FakeIdentityProvider::new`]:go[`NewFakeIdentityProvider`]:php[`FakeIdentityProvider::make`] with the address of the company login and the ID of its key. Then:

1. :rust[Fake Laravel's HTTP client, and answer the address of the company's keys with `jwk_set`.]:go[Fake Laravel's HTTP client, and answer the address of the company's keys with `JWKSet`.]:php[Call `publishKeys` with the address of the company's keys. Laravel's HTTP client then answers it with the fake's own keys, which `jwkSet` returns.]
2. Sign the user's details with :rust[`id_jag`]:go[`IDJAG`]:php[`idJag`], and send the result to the panel as the client would.

## Testing the MCP server [#mcp]

### Reading with a token

An AI client may do only what its [access token](../ai-and-api/access-tokens.md) allows. This test creates a token that reads orders, then checks which tools the client sees:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/mcp.rs#test-and-deploy/test-extensions/mcp-1]{meta='title="tests/mcp.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/mcp/tests/mcp_test.go#test-and-deploy/test-extensions/mcp-1]{meta='title="tests/mcp_test.go"'}

::include[../../php/examples/shop/tests/Samples/McpReadTest.php#test-and-deploy/test-extensions/mcp-1]{meta='title="tests/Feature/McpTest.php"'}

:::rust
You may leave out the token. The helper then creates one with the `scopes`, `only` and `only_tenants` that you set on it. A token you create yourself is called "Test token", unless you name it with `name`.

To read all the tools, use `names` on the list. The `definition` of a tool holds the values it takes and returns. To read a tool's answer, use `structured` for its data and `text` for the text that the model reads.
:::

:::go
You may leave out the token. The helper then creates one with the `Scopes`, `Only` and `OnlyTenants` that you set on it. A token you create yourself is called "Test token", unless you set its `Name`.

To read all the tools, use `Names` on the list. The `Definition` of a tool holds the values it takes and returns. To read a tool's answer, use `Structured` for its data and `Text` for the text that the model reads.
:::

:::php
The `mcp` method of `$this->panel()` takes the token and returns a client. Its `tools` method lists the names of the tools, and `tool` runs one. Read what a tool answers with Laravel's JSON assertions. The data is in `result.structuredContent`, and the text that the model reads is in `result.content`.
:::

Text that a customer wrote may try to give the AI model orders, so Halogen marks it as untrusted. :rust[Check the mark with `assert_untrusted`.]:go[Check the mark with `AssertUntrusted`.]:php[Check that `result.content.0.text` says so.]

### Confirming a change

Before it deletes a record, the server asks the user. Say no first, then yes, then send the same yes again:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/mcp.rs#test-and-deploy/test-extensions/mcp-2]{meta='title="tests/mcp.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/mcp/tests/confirmation_test.go#test-and-deploy/test-extensions/mcp-2]{meta='title="tests/confirmation_test.go"'}

::include[../../php/examples/shop/tests/Samples/McpDeleteTest.php#test-and-deploy/test-extensions/mcp-2]{meta='title="tests/Feature/ConfirmationTest.php"'}

The second yes must fail, because each confirmation works once.

:::rust
A client may not be able to ask its user. Set what it can do with `capabilities`, and check that the server answers `confirmation_unavailable`. If the client opens a page instead, check the address with `assert_input_required_at`. For any other reply, use `cancel` or `answer`. Each question carries a state, which the client sends back with its reply. To test a changed one, read it with `request_state`.
:::

:::go
A client may not be able to ask its user. Set what it can do with `Capabilities`, and check that the server answers `confirmation_unavailable`. If the client opens a page instead, check the address with `AssertInputRequiredAt`. For any other reply, use `Cancel` or `Answer`. Each question carries a state, which the client sends back with its reply. To test a changed one, read it with `RequestState`.
:::

:::php
Answer a question with `accept` or `decline`, which take the response that asked.

A client may not be able to ask its user. Set what it can do with `capabilities`, as in `capabilities([])` for one that can't ask at all, and check that the server answers `confirmation_unavailable`.
:::

### Checking errors and long work

The server reports a failure in one of three places:

- A wrong token fails with an HTTP status.
- A wrong request fails with a code:rust[, which `assert_error_code` checks]:go[, which `AssertErrorCode` checks]:php[ in `error.code`].
- A tool that can't do its work answers with its own error:rust[, which `assert_tool_error` checks]:go[, which `AssertToolError` checks]:php[ in `result.structuredContent.error`].

:::rust
A tool that runs in the queue answers with a task. Get its ID with `assert_task_started` and the fake queue, as in `assert_task_started::<ArchiveSelected>(&queue)`. Then follow it with `task` and stop it with `cancel_task`.

To send any other request, use `call`, and read its answer with `result`. If you need to change the request before you send it, such as one of its headers, use `request`. To read what the server offers, use `discover`.
:::

:::go
A tool that runs in the queue answers with a task. Get its ID with `AssertTaskStarted`. Then follow it with `Task` and stop it with `CancelTask`.

To send any other request, use `Call`, and read its answer with `Result`. To send another header, add it with `WithHeader`. To read what the server offers, use `Discover`.
:::

:::php
To send any other method of the protocol, use `call`. For example, a client that declares the `io.modelcontextprotocol/tasks` extension gets a task for a tool that runs in the queue. Follow it with `call('tasks/get', ['taskId' => $id])`, and stop it with `tasks/cancel`.
:::

## Testing the HTTP API [#http-api]

### Reading and saving

Your panel must serve [the API](../ai-and-api/http-api.md).:php[ You call it with Laravel's own HTTP tests.] Each record comes with a tag, which you send back when you save:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/http_api.rs#test-and-deploy/test-extensions/http-api-1]{meta='title="tests/api.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/http-api/tests/api_test.go#test-and-deploy/test-extensions/http-api-1]{meta='title="tests/api_test.go"'}

::include[../../php/examples/shop/tests/Samples/OrdersApiTest.php#test-and-deploy/test-extensions/http-api-1]{meta='title="tests/Feature/ApiTest.php"'}

### Checking what fails

By default, a save without the tag, with a wrong value or with an old tag must fail. Check that each of them changes nothing:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/http_api.rs#test-and-deploy/test-extensions/http-api-2]{meta='title="tests/api.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/http-api/tests/problems_test.go#test-and-deploy/test-extensions/http-api-2]{meta='title="tests/problems_test.go"'}

::include[../../php/examples/shop/tests/Samples/OrdersApiTest.php#test-and-deploy/test-extensions/http-api-2]{meta='title="tests/Feature/ApiTest.php"'}

These answers have the statuses `428`, `422` and `412`.:rust[ If the resource uses `without_version_check`, the first and the last save go through, because it doesn't compare the tag.]:go[ If the resource uses `WithoutVersionCheck`, the first and the last save go through, because it doesn't compare the tag.]

### Running an action

A client needs the scope for actions. Try without it first, then compare the records that ran with the ones you asked for:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/http_api.rs#test-and-deploy/test-extensions/http-api-3]{meta='title="tests/api.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/http-api/tests/problems_test.go#test-and-deploy/test-extensions/http-api-3]{meta='title="tests/problems_test.go"'}

::include[../../php/examples/shop/tests/Samples/OrdersApiTest.php#test-and-deploy/test-extensions/http-api-3]{meta='title="tests/Feature/ApiTest.php"'}

A client may also be kept to some resources or stores with :rust[`only` and `only_tenants`]:go[`Only` and `OnlyTenants`]:php[`only` and `onlyTenants` on the grant]. Any other record must answer `404`.

An action that runs in the queue answers `202`:rust[, which `assert_accepted` checks. Read its progress with `run` and the `Location` header.]:go[, which `AssertRunQueued` checks. Read its progress with `Run` and the `Location` header.]:php[. Read its progress at the address in the `Location` header.]

:::rust
Fake the queue before the request, then [run the jobs](actions-and-accounts.md#testing-a-queued-action) and read the progress again.
:::

:::go
Start the test's client with `laraveltest.Queue("database")`. Then call `client.Command("queue:work --stop-when-empty")`, and read the progress again.
:::

### Sending other requests

:::rust
You may create and delete records with `post` and `delete`, and list them with `index`. Use `search` to find records and `openapi` to fetch the API description.

For anything else, use `request`. Add a header with `header` and a body with `json`. To change the request further with Laravel's own helpers, call `build`. To send a token that you created, use `token`.
:::

:::go
You may create and delete records with `Post` and `Delete`, and list them with `Index`. Use `Search` to find records and `OpenAPI` to fetch the API description.

For anything else, use `Request`. Add a header with `WithHeader`. To send a token that you created, use `Token`.
:::

:::php
Every other address of the API works the same way. Use `postJson` and `deleteJson` to create and delete records, and `getJson` to list them, to search at `/admin/api/search` and to read the description at `/admin/api/openapi.json`. To send a header with a request, use `withHeader`.
:::

## Testing the assistant [#assistant]

### Scripting the answers

With a fake model, your tests need no key and no network. Install it with :rust[`fake_assistant`]:go[`FakeAssistant`]:php[`fakeAssistant`] before you create the assistant, or the test may call the real one. Then write what the model answers, and check what it was sent:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/assistant.rs#test-and-deploy/test-extensions/assistant-answer]{meta='title="tests/assistant.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/assistant/tests/answer_test.go#test-and-deploy/test-extensions/assistant-answer]{meta='title="tests/answer_test.go"'}

::include[../../php/examples/shop/tests/Samples/AssistantAnswerTest.php#test-and-deploy/test-extensions/assistant-answer]{meta='title="tests/Feature/AssistantAnswerTest.php"'}

The last line matters most. The AI may not read the notes of an order, so the model must never receive them. :rust[To look at everything the model was sent, use `sent`.]:go[To look at everything the model was sent, use `Sent`.]:php[You may also check the tools it was offered with `assertOffered`, and how often it was asked with `assertSteps`.]

:rust[A model may also use several tools at once, or write a text first. Script this with `Reply::calls` and `Reply::step`.]:go[A model may also use several tools at once, or write a text first. Script this with `CallsReply` and `StepReply`.]:php[A model may also use several tools at once. Script this with `andCall`, as in `Reply::call('get-shared-context')->andCall('list-records', ['resource' => 'orders'])`. If a call needs what the last one read, pass a function, which receives that result.]

### Approving a change

The assistant asks before it changes a record. Check that nothing has changed yet, then approve:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/assistant.rs#test-and-deploy/test-extensions/assistant-approval]{meta='title="tests/assistant.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/assistant/tests/approval_test.go#test-and-deploy/test-extensions/assistant-approval]{meta='title="tests/approval_test.go"'}

::include[../../php/examples/shop/tests/Samples/AssistantApprovalTest.php#test-and-deploy/test-extensions/assistant-approval]{meta='title="tests/Feature/AssistantApprovalTest.php"'}

The second approval must answer `409`, so the order ships once.

### Declining a change

If the user says no, the record stays and the model learns why:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/assistant.rs#test-and-deploy/test-extensions/assistant-decline]{meta='title="tests/assistant.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/assistant/tests/decline_test.go#test-and-deploy/test-extensions/assistant-decline]{meta='title="tests/decline_test.go"'}

::include[../../php/examples/shop/tests/Samples/AssistantDeclineTest.php#test-and-deploy/test-extensions/assistant-decline]{meta='title="tests/Feature/AssistantDeclineTest.php"'}

### Sharing the open page

A user may share what they look at with the assistant. This test shares an order, and checks that its notes stay private:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/assistant.rs#test-and-deploy/test-extensions/assistant-shared-context]{meta='title="tests/assistant.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/assistant/tests/shared_context_test.go#test-and-deploy/test-extensions/assistant-shared-context]{meta='title="tests/shared_context_test.go"'}

::include[../../php/examples/shop/tests/Samples/AssistantSharedPageTest.php#test-and-deploy/test-extensions/assistant-shared-context]{meta='title="tests/Feature/AssistantSharedPageTest.php"'}

You may also share a list, the selected rows or an open form, with :rust[`share_list`, `share_selection` and `share_form`]:go[`ShareList`, `ShareSelection` and `ShareForm`]:php[`shareList`, `shareSelection` and `shareForm`]. If the record is under a parent, build what you share yourself and pass it to :rust[`share`]:go[`Share`]:php[`share`].

### Testing limits and failures

By default, a user may send ten messages a minute. The first of these tests sends one more. The second one lets the model fail:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/assistant.rs#test-and-deploy/test-extensions/assistant-limits]{meta='title="tests/assistant.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/assistant/tests/limits_test.go#test-and-deploy/test-extensions/assistant-limits]{meta='title="tests/limits_test.go"'}

::include[../../php/examples/shop/tests/Samples/AssistantLimitsTest.php#test-and-deploy/test-extensions/assistant-limits]{meta='title="tests/Feature/AssistantLimitsTest.php"'}

A few other cases have a helper:

:::rust
- A model that refuses with an HTTP status is `Reply::refusal`.
- The tokens that count for the user's budget are set with `usage`.
- A slow answer is `held`. Stop it with `stop`, or let it go on with `release`.
- An answer that goes on after a lost connection is read with `follow`.
- An answer that failed is checked with `assert_failed` and its message.
- A wait for the provider is checked with `assert_waited` and its seconds.
- The saved messages are read with `show`, and any other request is sent with `request_to`.
- An older conversation continues with `in_conversation` and its ID. The ID of the current one is in `conversation`.

You may also read an answer yourself. The `text` method returns its text, and `waiting` the changes that wait for the user. The pieces of the message are in `parts`, the stream that brought them in `chunks` and the status of the request in `http_status`.
:::

:::go
- A model that refuses with an HTTP status is `RefusalReply`.
- The tokens that count for the user's budget are set with `Usage`.
- A slow answer is `Held`. Stop it with `Stop`, or let it go on with `Release`.
- An answer that goes on after a lost connection is read with `Follow`.
- An answer that failed is checked with `AssertFailed` and its message.
- A wait for the provider is checked with `AssertWaited` and its seconds. Script the wait with `Waited`.
- The saved messages are read with `Show`, and any other request is sent with `RequestTo`.
- An older conversation continues with `InConversation` and its ID. The ID of the current one is in `Conversation`.

You may also read an answer yourself. The `Text` method returns its text, and `Waiting` the changes that wait for the user. The whole message is in `Message`.
:::

:::php
- A model that refuses with an HTTP status is `Reply::failure` with that status.
- The tokens that count for the user's budget are set with `usage`.
- To run code while an answer is on its way, such as a `stop`, pass a function to `during`.
- An answer that goes on in another page is read with `follow`.
- An answer that failed is checked with `assertFailed` and its message.
- The saved messages are read with `show`, and any other request is sent with `request`.
- An older conversation continues with `in` and its ID. The ID of the current one is in `conversation`.

You may also read an answer yourself. The `text` method returns its text, and `waiting` the changes that wait for the user. The stream that brought it is in `chunks`, and the response in `response`.
:::

### Testing a screen

The assistant may answer with [a screen](../ai-and-api/assistant-screens.md) instead of text. To test one without a model, pass it to :rust[`resolve_screen`]:go[`ResolveScreen`]:php[`resolveScreen`] with a user. Check that this user may see it with :rust[`assert_resolved`]:go[`AssertResolved`]:php[`assertResolved`]. If it names a value that they may not read, check the refusal with :rust[`assert_fault`]:go[`AssertFault`]:php[`assertFault`], which takes the place and the message.:go[ To check what the screen shows, use `AssertScreen`.]:php[ What it shows is in the resolution's `view`.]

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Plugin | `assert_plugin_conforms`, `assert_plugin_conforms_in` | `AssertPluginConforms` | `assertPluginConforms` | Check a plugin. |
| Small application | `plugin_app`, `FixtureUser`, `FixtureNotification` | `FixtureNotifications`, `FixtureMigrations` |  | Test a plugin on its own. |
| Component | `assert_custom_props` | `AssertCustomProps` | `assertCustomProps` | Check the values of a component. |
| Record store | `StoreFixtures`, `assert_store_conforms` | `NewStoreFixtures`, `AssertStoreConforms` | `StoreFixtures`, `assertStoreConforms` | Check a store of records. |
| Look | `assert_renderer_conforms`, `assert_theme_conforms`, `assert_icon_set_conforms` | `AssertRendererConforms`, `AssertThemeConforms`, `AssertIconSetConforms`, `NewFixtureRenderer` | `assertRendererConforms`, `assertThemeConforms`, `assertIconSetConforms` | Check a renderer, a theme or icons. |
| Fake search | `FakeGlobalSearchProvider`, `result`, `searches`, `assert_searched`, `assert_nothing_searched`, `assert_global_search_provider_results` | `NewFakeGlobalSearchProvider`, `Result`, `Searches`, `AssertSearched`, `AssertNothingSearched`, `AssertGlobalSearchProviderResults` |  | Stand in for a search of your own. |
| Fake translations | `FakeTranslations`, `translates`, `fallback` | `NewFakeTranslations`, `Translates`, `Fallback` |  | Stand in for the store of translated values. |
| Fake company login | `FakeIdentityProvider`, `jwk_set`, `id_jag` | `NewFakeIdentityProvider`, `JWKSet`, `IDJAG` |  | Stand in for a company login. |
| Access token | `access_token`, `name`, `expires_in`, `create` | `CreateAccessToken` | `AccessTokens::create` | Create a token. |
| Rights | `scopes`, `only`, `only_tenants`, `token` | `Scopes`, `Only`, `OnlyTenants`, `Token` | `Grant::make`, `only`, `onlyTenants` | Limit what a client may do. |
| MCP client | `mcp`, `tools`, `tool`, `call`, `discover`, `capabilities`, `request` | `NewMCP`, `Tools`, `Tool`, `Call`, `Discover`, `Capabilities`, `WithHeader` | `mcp`, `tools`, `tool`, `call`, `capabilities` | Send a request to the MCP server. |
| MCP confirmation | `accept`, `decline`, `cancel`, `answer` | `Accept`, `Decline`, `Cancel`, `Answer` | `accept`, `decline` | Answer the question of a tool. |
| MCP answer | `names`, `definition`, `result`, `structured`, `text`, `request_state` | `Names`, `Definition`, `Result`, `Structured`, `Text`, `RequestState` |  | Read an answer yourself. |
| MCP task | `task`, `cancel_task`, `assert_task_started` | `Task`, `CancelTask`, `AssertTaskStarted` |  | Follow work in the queue. |
| MCP checks | `assert_listed`, `assert_not_listed`, `assert_ok`, `assert_structured`, `assert_untrusted`, `assert_input_required`, `assert_input_required_at`, `assert_error_code`, `assert_tool_error` | `AssertListed`, `AssertNotListed`, `AssertOK`, `AssertStructured`, `AssertUntrusted`, `AssertInputRequired`, `AssertInputRequiredAt`, `AssertErrorCode`, `AssertToolError` |  | Check an answer of the MCP server. |
| API client | `api`, `index`, `get`, `post`, `patch`, `delete`, `action`, `search`, `openapi`, `run`, `request`, `header`, `json`, `build` | `NewAPI`, `Index`, `Get`, `Post`, `Patch`, `Delete`, `Action`, `Search`, `OpenAPI`, `Run`, `Request`, `WithHeader` |  | Send a request to the API. |
| API checks | `assert_problem`, `assert_problem_status`, `assert_precondition_required`, `assert_precondition_failed`, `assert_accepted` | `AssertProblem`, `AssertProblemStatus`, `AssertPreconditionRequired`, `AssertPreconditionFailed`, `AssertRunQueued` |  | Check an answer of the API. |
| Model | `fake_assistant`, `script`, `release`, `sent`, `assert_sent`, `assert_not_prompted` | `FakeAssistant`, `Script`, `Release`, `Sent`, `AssertSent`, `AssertNotPrompted` | `fakeAssistant`, `script`, `assertPrompted`, `assertNotPrompted`, `assertOffered`, `assertSteps` | Stand in for the AI model. |
| Reply | `Reply::text`, `Reply::call`, `Reply::calls`, `Reply::step`, `Reply::failure`, `Reply::refusal` | `TextReply`, `CallReply`, `CallsReply`, `StepReply`, `FailureReply`, `RefusalReply` | `Reply::text`, `Reply::call`, `andCall`, `Reply::failure` | Write what the model answers. |
| Slow or counted reply | `held`, `usage` | `Held`, `Waited`, `Usage` | `during`, `usage` | Hold a reply, or count its tokens. |
| Conversation | `assistant`, `send`, `approve`, `decline`, `stop`, `follow`, `show`, `conversation`, `in_conversation`, `request_to` | `NewAssistant`, `Send`, `Approve`, `Decline`, `Stop`, `Follow`, `Show`, `Conversation`, `InConversation`, `RequestTo` | `assistant`, `send`, `approve`, `decline`, `stop`, `follow`, `show`, `conversation`, `in`, `request` | Talk to the assistant. |
| Shared page | `share_record`, `share_list`, `share_selection`, `share_form`, `share` | `ShareRecord`, `ShareList`, `ShareSelection`, `ShareForm`, `Share` | `shareRecord`, `shareList`, `shareSelection`, `shareForm`, `share` | Share what the user looks at. |
| Answer | `assert_status`, `assert_text`, `assert_tool_called`, `assert_tool_error`, `assert_proposed`, `assert_nothing_proposed`, `assert_failed`, `assert_waited`, `assert_http_status` | `AssertStatus`, `AssertText`, `AssertToolCalled`, `AssertToolError`, `AssertProposed`, `AssertNothingProposed`, `AssertFailed`, `AssertWaited`, `AssertHTTPStatus` | `assertStatus`, `assertText`, `assertToolCalled`, `assertToolError`, `assertProposed`, `assertNothingProposed`, `assertFailed`, `assertHttpStatus` | Check an answer of the assistant. |
| Read an answer | `text`, `waiting`, `parts`, `chunks`, `http_status` | `Text`, `Waiting` | `text`, `waiting`, `chunks` | Read an answer of the assistant yourself. |
| Screen | `resolve_screen`, `assert_resolved`, `assert_fault` | `ResolveScreen`, `AssertResolved`, `AssertFault`, `AssertScreen` | `resolveScreen`, `assertResolved`, `assertFault` | Check a screen that the assistant draws. |
