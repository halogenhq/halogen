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

A plugin, a script and an AI client each reach your panel in their own way. Halogen has helpers for all three, so your tests need no browser and no real AI model.

For a plugin, start with one check. It tells you whether the plugin fits the panel:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/mod.rs#test-and-deploy/test-extensions/1]{meta='title="tests/stock_alerts_plugin.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/tests/stock_alerts_test.go#test-and-deploy/test-extensions/1]{meta='title="tests/stock_alerts_test.go"'}

::include[../../php/examples/shop/tests/Samples/StockAlertsPluginTest.php#test-and-deploy/test-extensions/1]{meta='title="tests/Feature/StockAlertsPluginTest.php"'}

The helper starts :rust[a panel]:go[a panel]:php[your `admin` panel] with the plugin, and checks that the plugin's files were built for your version of Halogen. It also compares the values of the plugin's components with their schema files.

:::rust
The helper skips a component without a schema file.
:::

:::go
The last value is the directory of these schema files. If a component has no file there, the test fails.
:::

:::php
The second value is the directory of these schema files. If a component has no file there, the test fails. If the plugin has no components of its own, leave this value out.

Install the package that reads the schema files. A plugin with [its own repository](../plugins/publish-a-plugin.md) has it already:

```sh
composer require opis/json-schema --dev
```

With this package, the other helpers also check that each page has the shape that the browser expects.
:::

## Testing a plugin

### Using a panel of your own

A plugin may need a panel with certain settings or tenants. Build that panel in the test:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/mod.rs#test-and-deploy/test-extensions/2]{meta='title="tests/maintenance_banner.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/tests/suppliers_test.go#test-and-deploy/test-extensions/2]{meta='title="tests/suppliers_test.go"'}

::include[../../php/examples/shop/tests/SuppliersPanelProvider.php#test-and-deploy/test-extensions/2]{meta='title="tests/SuppliersPanelProvider.php"'}

::include[../../php/examples/shop/tests/Samples/SuppliersPanelTest.php#test-and-deploy/test-extensions/2]{meta='title="tests/Feature/SuppliersPanelTest.php"'}

### Testing a plugin without an application

If a plugin has [its own repository](../plugins/publish-a-plugin.md), there is no application around it. Build a small one in the test:

::include[../../rust/examples/shop/tests/plugin_crate.rs#test-and-deploy/test-extensions/3]{meta='title="tests/common/mod.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/module/maintenance_banner_test.go#test-and-deploy/test-extensions/3]{meta='title="maintenance_banner_test.go"'}

::include[../../php/examples/shop/docs/announcements/tests/TestCase.php#test-and-deploy/test-extensions/3]{meta='title="php/tests/TestCase.php"'}

::include[../../php/examples/shop/docs/announcements/tests/AdminPanelProvider.php#test-and-deploy/test-extensions/3]{meta='title="php/tests/AdminPanelProvider.php"'}

:::rust
The `plugin_app` helper needs the `database-sqlite` feature. Keep these tests in a file of their own, away from the login pages of an application.

`FixtureUser` is a user who may open the panel. If your plugin sends notifications to the bell, add `FixtureNotification` to the panel.
:::

:::go
If your plugin sends notifications to the bell, add `FixtureNotifications()` to the panel and `FixtureMigrations` to your migrations.
:::

:::php
[Testbench](https://packages.tools/testbench) builds the application, and starts the service providers in the list. If you create your plugin with `make:halogen-plugin`, it writes both files for you.
:::

:::rust
Your plugin may ask something of the user, such as who may publish. If so, write a user type of your own:
:::

:::php
Your plugin may ask something of the user, such as who may publish. If so, write a user model of your own, which needs no table:
:::

::include[../../rust/examples/shop/tests/plugin_crate.rs#test-and-deploy/test-extensions/tests-own-user]{meta='title="tests/announcements.rs"'}

::include[../../php/examples/shop/docs/announcements/tests/Colleague.php#test-and-deploy/test-extensions/tests-own-user]{meta='title="php/tests/Colleague.php"'}

::include[../../php/examples/shop/docs/announcements/tests/AnnouncementsTest.php#test-and-deploy/test-extensions/tests-own-user]{meta='title="php/tests/AnnouncementsTest.php"'}

### Testing a component

Each [custom component](../customization/custom-components.md) has a schema file, which describes the values that it receives. This test compares the values with the file:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/mod.rs#test-and-deploy/test-extensions/4]{meta='title="tests/components.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/tests/components_test.go#test-and-deploy/test-extensions/4]{meta='title="tests/components_test.go"'}

::include[../../php/examples/shop/tests/Samples/StockStepperTest.php#test-and-deploy/test-extensions/4]{meta='title="tests/Feature/StockStepperTest.php"'}

:rust[This check doesn't cover a value that you compute on each request. To check such a value, open the page that shows the component.]:go[This check doesn't cover a value that you compute on each request. To check such a value, open the page that shows the component.]:php[The test opens the page, so it also covers a value that you compute on each request.]

### Testing records of your own

A resource may read its records from [a store that you write](../resources/custom-data-sources.md). Shop has one for the rates of its carriers. In the test, describe what the store holds:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/mod.rs#test-and-deploy/test-extensions/6]{meta='title="tests/rate_cards.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/tests/rate_cards_test.go#test-and-deploy/test-extensions/6]{meta='title="tests/rate_cards_test.go"'}

::include[../../php/examples/shop/tests/Samples/RateCardsTest.php#test-and-deploy/test-extensions/6]{meta='title="tests/Feature/RateCardsTest.php"'}

:rust[Pass this description to `assert_store_conforms`.]:go[Pass this description to `AssertStoreConforms`.]:php[Pass the store and this description to `assertStoreConforms`.] The helper lists, searches and sorts the records, and checks each answer. The `outside` key belongs to a record that this user must never see.

If your store also saves records, describe the values to save with :rust[`create`]:go[`Create`]:php[`create`] and :rust[`update`]:go[`Update`]:php[`update`]. If its records have versions, the helper also checks that the store refuses a stale save.

### Testing a renderer, a theme or icons

:rust[If you wrote a renderer, check the files that it ships:]:go[If you wrote a renderer, check the files that it ships:]:php[If you wrote a renderer, pass its class to `assertRendererConforms`, which checks the files that it ships.]

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/mod.rs#test-and-deploy/test-extensions/7]{meta='title="tests/contract.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/tests/renderer_test.go#test-and-deploy/test-extensions/7]{meta='title="tests/renderer_test.go"'}

This check doesn't draw anything. The [renderer contract](../shared/renderer-contract.md) says how to test what the renderer shows.

For a [theme](../customization/themes.md#testing-the-theme), use :rust[`assert_theme_conforms`]:go[`AssertThemeConforms`]:php[`assertThemeConforms`]. For a set of icons, use :rust[`assert_icon_set_conforms`]:go[`AssertIconSetConforms`]:php[`assertIconSetConforms`].:php[ Pass it the set that you add to the panel, such as `PhosphorIcons::make()`.]

### Replacing a service

A plugin may bring a service that Halogen calls. In a test, you may use a fake instead. :rust[Add the fake to the panel of your test.]:go[Add the fake to the panel of your test.]:php[Give the fake to Laravel in place of the real service.] :go[If your test draws no page, you may also use `NewFixtureRenderer` as the renderer of the panel.]

**A search of your own.** Create the fake with an ID and a label, as in :rust[`FakeGlobalSearchProvider::new("help", "Help")`]:go[`NewFakeGlobalSearchProvider[models.User]("help", "Help")`]:php[`FakeGlobalSearchProvider::make('help', 'Help')`]. Then:

- Add what every search finds with :rust[`result`]:go[`Result`]:php[`result`], which takes a title and an address.:php[ Give the fake to Laravel with `$this->swap(HelpCenter::class, $help)`, where `HelpCenter` is the class that your panel names.]
- Search the panel:php[ with `$this->panel()->globalSearch('refund')`], and check the titles with :rust[`assert_global_search_provider_results`]:go[`AssertGlobalSearchProviderResults`]:php[`assertGlobalSearchProviderResults`].
- Check what the user searched for with :rust[`assert_searched`]:go[`AssertSearched`]:php[`assertSearched`], or that they searched for nothing with :rust[`assert_nothing_searched`]:go[`AssertNothingSearched`]:php[`assertNothingSearched`]. To read every search, use :rust[`searches`]:go[`Searches`]:php[`searches`].

**The store of translated values.** Create the fake with :rust[`FakeTranslations::new()`]:go[`NewFakeTranslations()`]:php[`FakeTranslations::make()`], and name the translated columns with :rust[`translates`]:go[`Translates`]:php[`translates`]. If a value is missing in one language, :rust[`fallback`]:go[`Fallback`]:php[`fallback`] names the language to show instead.:php[ Give the fake to Laravel in place of the class that you passed to `translationDriver`. On the model, cast each translated column to an `array`.]

**The company login of an AI client.** :rust[This fake needs the `testing` feature. ]Create it with :rust[`FakeIdentityProvider::new`]:go[`NewFakeIdentityProvider`]:php[`FakeIdentityProvider::make`], the address of the company login and the ID of its key. Then:

1. :rust[Fake Laravel's HTTP client, and answer the address of the company's keys with `jwk_set`.]:go[Fake Laravel's HTTP client, and answer the address of the company's keys with `JWKSet`.]:php[Call `publishKeys` with the address of the company's keys. Laravel's HTTP client then answers this address with the fake's own keys, which `jwkSet` returns.]
2. Sign the user's details with :rust[`id_jag`]:go[`IDJAG`]:php[`idJag`], and send the result to the panel as the client would.

## Testing the MCP server [#mcp]

### Reading with a token

An AI client may do only what its [access token](../ai-and-api/access-tokens.md) allows. This test creates a token that reads orders, then checks which tools the client gets:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/mcp.rs#test-and-deploy/test-extensions/mcp-1]{meta='title="tests/mcp.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/mcp/tests/mcp_test.go#test-and-deploy/test-extensions/mcp-1]{meta='title="tests/mcp_test.go"'}

::include[../../php/examples/shop/tests/Samples/McpReadTest.php#test-and-deploy/test-extensions/mcp-1]{meta='title="tests/Feature/McpTest.php"'}

:::rust
You may leave out the token. The helper then creates one with the `scopes`, `only` and `only_tenants` that you set on it. If you create a token yourself, its name is "Test token" unless you set another with `name`.

To read the names of all the tools, use `names` on the list. The `definition` of a tool holds the values that it takes and returns. To read a tool's answer, use `structured` for its data and `text` for the text that the model reads.
:::

:::go
You may leave out the token. The helper then creates one with the `Scopes`, `Only` and `OnlyTenants` that you set on it. If you create a token yourself, its name is "Test token" unless you set its `Name`.

To read the names of all the tools, use `Names` on the list. The `Definition` of a tool holds the values that it takes and returns. To read a tool's answer, use `Structured` for its data and `Text` for the text that the model reads.
:::

:::php
Pass the token to `mcp`, which returns a client. Its `tools` method lists the names of the tools, and `tool` runs one of them. Check what a tool answers with Laravel's JSON assertions. The data is in `result.structuredContent`, and the text that the model reads is in `result.content`.
:::

Text that a customer wrote may try to give orders to the AI model, so Halogen marks it as untrusted. :rust[Check the mark with `assert_untrusted`.]:go[Check the mark with `AssertUntrusted`.]:php[Check that `result.content.0.text` says so.]

### Confirming a change

The server asks the user before it deletes a record. Say no first, then yes, then send the same yes again:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/mcp.rs#test-and-deploy/test-extensions/mcp-2]{meta='title="tests/mcp.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/mcp/tests/confirmation_test.go#test-and-deploy/test-extensions/mcp-2]{meta='title="tests/confirmation_test.go"'}

::include[../../php/examples/shop/tests/Samples/McpDeleteTest.php#test-and-deploy/test-extensions/mcp-2]{meta='title="tests/Feature/ConfirmationTest.php"'}

The second yes must fail, because each confirmation works once.

:::rust
Some clients can't ask their user. Set what the client can do with `capabilities`, and check that the server answers `confirmation_unavailable`. If the client opens a page instead, check the address with `assert_input_required_at`.

For any other reply, use `cancel` or `answer`. Each question carries a state, which the client sends back with its reply. To test a state that somebody changed, read it with `request_state`.
:::

:::go
Some clients can't ask their user. Set what the client can do with `Capabilities`, and check that the server answers `confirmation_unavailable`. If the client opens a page instead, check the address with `AssertInputRequiredAt`.

For any other reply, use `Cancel` or `Answer`. Each question carries a state, which the client sends back with its reply. To test a state that somebody changed, read it with `RequestState`.
:::

:::php
Answer a question with `accept` or `decline`, and pass the response that asked.

Some clients can't ask their user. Set what the client can do with `capabilities`, as in `capabilities([])` for a client that can't ask at all. Then check that the server answers `confirmation_unavailable`.
:::

### Checking errors and long work

The server reports a failure in one of three places:

- If the token is wrong, the answer has the HTTP status of an error.
- If the request is wrong, the answer has an error code:rust[. Check it with `assert_error_code`.]:go[. Check it with `AssertErrorCode`.]:php[ in `error.code`.]
- If a tool can't do its work, it answers with an error of its own:rust[. Check it with `assert_tool_error`.]:go[. Check it with `AssertToolError`.]:php[ in `result.structuredContent.error`.]

:::rust
If a tool runs in the queue, it answers with a task. Get the ID of the task with `assert_task_started` and the fake queue, as in `assert_task_started::<ArchiveSelected>(&queue)`. Then follow the task with `task`, and stop it with `cancel_task`.

To send any other request, use `call`, and read its answer with `result`. If you need to change the request before you send it, such as one of its headers, use `request`. To read what the server offers, use `discover`.
:::

:::go
If a tool runs in the queue, it answers with a task. Get the ID of the task with `AssertTaskStarted`. Then follow the task with `Task`, and stop it with `CancelTask`.

To send any other request, use `Call`, and read its answer with `Result`. To change a header, use `WithHeader`. To read what the server offers, use `Discover`.
:::

:::php
To call any other method of the protocol, use `call`. For example, a client that declares the `io.modelcontextprotocol/tasks` extension gets a task when a tool runs in the queue. Follow the task with `call('tasks/get', ['taskId' => $id])`, and stop it with `tasks/cancel`.
:::

## Testing the HTTP API [#http-api]

### Reading and saving

Your panel must serve [the API](../ai-and-api/http-api.md) first.:php[ Call it with Laravel's own HTTP tests.] Each record comes with a tag, which you send back when you save:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/http_api.rs#test-and-deploy/test-extensions/http-api-1]{meta='title="tests/api.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/http-api/tests/api_test.go#test-and-deploy/test-extensions/http-api-1]{meta='title="tests/api_test.go"'}

::include[../../php/examples/shop/tests/Samples/OrdersApiTest.php#test-and-deploy/test-extensions/http-api-1]{meta='title="tests/Feature/ApiTest.php"'}

### Checking what fails

By default, the API refuses a save without the tag, a save with a wrong value and a save with an old tag. Check that none of them changes the record:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/http_api.rs#test-and-deploy/test-extensions/http-api-2]{meta='title="tests/api.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/http-api/tests/problems_test.go#test-and-deploy/test-extensions/http-api-2]{meta='title="tests/problems_test.go"'}

::include[../../php/examples/shop/tests/Samples/OrdersApiTest.php#test-and-deploy/test-extensions/http-api-2]{meta='title="tests/Feature/ApiTest.php"'}

The API answers these with `428`, `422` and `412`.:rust[ If the resource uses `without_version_check`, it doesn't compare the tag, so the first and the last save go through.]:go[ If the resource uses `WithoutVersionCheck`, it doesn't compare the tag, so the first and the last save go through.]

### Running an action

A client needs the scope for actions. Try the action without this scope first. Then run it, and compare the records that changed with the ones that you asked for:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/http_api.rs#test-and-deploy/test-extensions/http-api-3]{meta='title="tests/api.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/http-api/tests/problems_test.go#test-and-deploy/test-extensions/http-api-3]{meta='title="tests/problems_test.go"'}

::include[../../php/examples/shop/tests/Samples/OrdersApiTest.php#test-and-deploy/test-extensions/http-api-3]{meta='title="tests/Feature/ApiTest.php"'}

You may also limit a client to some resources or stores with :rust[`only` and `only_tenants`]:go[`Only` and `OnlyTenants`]:php[`only` and `onlyTenants` on the grant]. Any other record must answer `404`.

If an action runs in the queue, the API answers `202`. :rust[Check this with `assert_accepted`. Then pass the `Location` header to `run` to read the progress.]:go[Check this with `AssertRunQueued`. Then pass the `Location` header to `Run` to read the progress.]:php[Read the progress at the address in the `Location` header.]

:::rust
To see the progress change, fake the queue before the request. Then [run the jobs](actions-and-accounts.md#testing-a-queued-action) and read the progress again.
:::

:::go
To see the progress change, start the test's client with `laraveltest.Queue("database")`. Then call `client.Command("queue:work --stop-when-empty")`, and read the progress again.
:::

### Sending other requests

:::rust
Create a record with `post`, delete one with `delete` and list them with `index`. Use `search` to find records, and `openapi` to fetch the description of the API.

For anything else, use `request`. Add a header with `header` and a body with `json`. To change the request further with Laravel's own helpers, call `build`. If you created a token yourself, send it with `token`.
:::

:::go
Create a record with `Post`, delete one with `Delete` and list them with `Index`. Use `Search` to find records, and `OpenAPI` to fetch the description of the API.

For anything else, use `Request`. Add a header with `WithHeader`. If you created a token yourself, send it with `Token`.
:::

:::php
Every other address of the API works the same way. Create a record with `postJson`, delete one with `deleteJson` and list them with `getJson`. You may also use `getJson` to search at `/admin/api/search`, and to read the description of the API at `/admin/api/openapi.json`. To send a header, use `withHeader`.
:::

## Testing the assistant [#assistant]

### Scripting the answers

A fake model answers what you write, so your tests need no key and no network. Install it with :rust[`fake_assistant`]:go[`FakeAssistant`]:php[`fakeAssistant`] before you create the assistant, or the test may call the real model. This test writes two answers, and checks what the model received:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/assistant.rs#test-and-deploy/test-extensions/assistant-answer]{meta='title="tests/assistant.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/assistant/tests/answer_test.go#test-and-deploy/test-extensions/assistant-answer]{meta='title="tests/answer_test.go"'}

::include[../../php/examples/shop/tests/Samples/AssistantAnswerTest.php#test-and-deploy/test-extensions/assistant-answer]{meta='title="tests/Feature/AssistantAnswerTest.php"'}

The last line matters most. The AI may not read the notes of an order, so the model must never receive them. :rust[To read everything that the model received, use `sent`.]:go[To read everything that the model received, use `Sent`.]:php[You may also check which tools it could use with `assertOffered`, and how often it was asked with `assertSteps`.]

If the model asks for an answer that you didn't write, the test fails.

:rust[A model may also use several tools at once, or write some text first. Script this with `Reply::calls` and `Reply::step`.]:go[A model may also use several tools at once, or write some text first. Script this with `CallsReply` and `StepReply`.]:php[A model may also use several tools at once. Script this with `andCall`, as in `Reply::call('get-shared-context')->andCall('list-records', ['resource' => 'orders'])`. If a call needs what the last tool returned, pass a function, which receives that result.]

### Approving a change

The assistant asks the user before it changes a record. Check that the record is still the same, then approve the change:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/assistant.rs#test-and-deploy/test-extensions/assistant-approval]{meta='title="tests/assistant.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/assistant/tests/approval_test.go#test-and-deploy/test-extensions/assistant-approval]{meta='title="tests/approval_test.go"'}

::include[../../php/examples/shop/tests/Samples/AssistantApprovalTest.php#test-and-deploy/test-extensions/assistant-approval]{meta='title="tests/Feature/AssistantApprovalTest.php"'}

The second approval must answer `409`, so the order ships only once.

### Declining a change

If the user says no, the record stays as it is, and the model receives the reason:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/assistant.rs#test-and-deploy/test-extensions/assistant-decline]{meta='title="tests/assistant.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/assistant/tests/decline_test.go#test-and-deploy/test-extensions/assistant-decline]{meta='title="tests/decline_test.go"'}

::include[../../php/examples/shop/tests/Samples/AssistantDeclineTest.php#test-and-deploy/test-extensions/assistant-decline]{meta='title="tests/Feature/AssistantDeclineTest.php"'}

### Sharing the open page

A user may share what they look at with the assistant. This test shares an order, and checks that its notes stay private:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/assistant.rs#test-and-deploy/test-extensions/assistant-shared-context]{meta='title="tests/assistant.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/assistant/tests/shared_context_test.go#test-and-deploy/test-extensions/assistant-shared-context]{meta='title="tests/shared_context_test.go"'}

::include[../../php/examples/shop/tests/Samples/AssistantSharedPageTest.php#test-and-deploy/test-extensions/assistant-shared-context]{meta='title="tests/Feature/AssistantSharedPageTest.php"'}

You may also share a list, the selected rows or an open form with :rust[`share_list`]:go[`ShareList`]:php[`shareList`], :rust[`share_selection`]:go[`ShareSelection`]:php[`shareSelection`] and :rust[`share_form`]:go[`ShareForm`]:php[`shareForm`]. If the record is under a parent, build what you share yourself and pass it to :rust[`share`]:go[`Share`]:php[`share`].

### Testing limits and failures

By default, a user may send ten messages a minute. The first of these tests sends one message more. In the second test, the model fails:

::include[../../rust/examples/shop/docs/test-and-deploy/tests/samples/test_extensions/assistant.rs#test-and-deploy/test-extensions/assistant-limits]{meta='title="tests/assistant.rs"'}

::include[../../go/examples/shop/docs/test-and-deploy/test-extensions/assistant/tests/limits_test.go#test-and-deploy/test-extensions/assistant-limits]{meta='title="tests/limits_test.go"'}

::include[../../php/examples/shop/tests/Samples/AssistantLimitsTest.php#test-and-deploy/test-extensions/assistant-limits]{meta='title="tests/Feature/AssistantLimitsTest.php"'}

Some other cases have a helper too:

:::rust
- To refuse with an HTTP status, use `Reply::refusal`.
- To set the tokens that count for the user's budget, use `usage`.
- To keep an answer open, use `held`. Then stop it with `stop`, or let it go on with `release`.
- To run code while the model answers, such as a delete, use `during`. To have the model run out of tokens in the middle, use `cut_short`.
- To read an answer that goes on after a lost connection, use `follow`.
- To check the message of a failed answer, use `assert_failed`.
- To check how many seconds the assistant waits for the provider, use `assert_waited`.
- To read the saved messages, use `show`. To send any other request, use `request_to`.
- To continue an older conversation, pass its ID to `in_conversation`. The ID of the current one is in `conversation`.

You may also read an answer yourself. Its text is in `text`, and the changes that wait for the user are in `waiting`. The parts of the message are in `parts`, the stream that brought them is in `chunks`, and the status of the request is in `http_status`.
:::

:::go
- To refuse with an HTTP status, use `RefusalReply`.
- To set the tokens that count for the user's budget, use `Usage`.
- To keep an answer open, use `Held`. Then stop it with `Stop`, or let it go on with `Release`.
- To run code while the model answers, such as a delete, use `During`. To have the model run out of tokens in the middle, use `CutShort`.
- To read an answer that goes on after a lost connection, use `Follow`.
- To check the message of a failed answer, use `AssertFailed`.
- To make the assistant wait for the provider, use `Waited`. Check the seconds with `AssertWaited`.
- To read the saved messages, use `Show`. To send any other request, use `RequestTo`.
- To continue an older conversation, pass its ID to `InConversation`. The ID of the current one is in `Conversation`.

You may also read an answer yourself. Its text is in `Text`, and the changes that wait for the user are in `Waiting`. The whole message is in `Message`.
:::

:::php
- To refuse with an HTTP status, pass that status to `Reply::failure`.
- To set the tokens that count for the user's budget, use `usage`.
- To run code while an answer is on its way, such as a `stop`, pass a function to `during`.
- To read an answer that goes on in another page, use `follow`.
- To check the message of a failed answer, use `assertFailed`.
- To read the saved messages, use `show`. To send any other request, use `request`.
- To continue an older conversation, pass its ID to `in`. The ID of the current one is in `conversation`.

You may also read an answer yourself. Its text is in `text`, and the changes that wait for the user are in `waiting`. The stream that brought it is in `chunks`, and the response is in `response`.
:::

### Testing a screen

The assistant may answer with [a screen](../ai-and-api/assistant-screens.md) instead of text. You may test a screen without a model. Pass it to :rust[`resolve_screen`]:go[`ResolveScreen`]:php[`resolveScreen`] with a user, and check that this user may see it with :rust[`assert_resolved`]:go[`AssertResolved`]:php[`assertResolved`]. If the screen names a value that the user may not read, check the refusal with :rust[`assert_fault`]:go[`AssertFault`]:php[`assertFault`], which takes the place and the message.:go[ To check what the screen shows, use `AssertScreen`.]:php[ What the screen shows is in the `view` of the result.]

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Plugin | `assert_plugin_conforms`, `assert_plugin_conforms_in` | `AssertPluginConforms` | `assertPluginConforms` | Check a plugin. |
| Small application | `plugin_app`, `FixtureUser`, `FixtureNotification` | `FixtureNotifications`, `FixtureMigrations` | `getPackageProviders` | Test a plugin on its own. |
| Component | `assert_custom_props` | `AssertCustomProps` | `assertCustomProps` | Check the values of a component. |
| Record store | `StoreFixtures`, `assert_store_conforms` | `NewStoreFixtures`, `AssertStoreConforms` | `StoreFixtures`, `assertStoreConforms` | Check a store of records. |
| Look | `assert_renderer_conforms`, `assert_theme_conforms`, `assert_icon_set_conforms` | `AssertRendererConforms`, `AssertThemeConforms`, `AssertIconSetConforms`, `NewFixtureRenderer` | `assertRendererConforms`, `assertThemeConforms`, `assertIconSetConforms` | Check a renderer, a theme or icons. |
| Fake search | `FakeGlobalSearchProvider`, `result`, `searches`, `assert_searched`, `assert_nothing_searched`, `assert_global_search_provider_results` | `NewFakeGlobalSearchProvider`, `Result`, `Searches`, `AssertSearched`, `AssertNothingSearched`, `AssertGlobalSearchProviderResults` | `FakeGlobalSearchProvider`, `result`, `searches`, `assertSearched`, `assertNothingSearched`, `assertGlobalSearchProviderResults` | Stand in for a search of your own. |
| Fake translations | `FakeTranslations`, `translates`, `fallback` | `NewFakeTranslations`, `Translates`, `Fallback` | `FakeTranslations`, `translates`, `fallback` | Stand in for the store of translated values. |
| Fake company login | `FakeIdentityProvider`, `jwk_set`, `id_jag` | `NewFakeIdentityProvider`, `JWKSet`, `IDJAG` | `FakeIdentityProvider`, `publishKeys`, `jwkSet`, `idJag` | Stand in for a company login. |
| Access token | `access_token`, `name`, `expires_in`, `create` | `CreateAccessToken` | `AccessTokens::create` | Create a token. |
| Rights | `scopes`, `only`, `only_tenants`, `token` | `Scopes`, `Only`, `OnlyTenants`, `Token` | `Grant::make`, `only`, `onlyTenants` | Limit what a client may do. |
| MCP client | `mcp`, `tools`, `tool`, `call`, `discover`, `capabilities`, `request` | `NewMCP`, `Tools`, `Tool`, `Call`, `Discover`, `Capabilities`, `WithHeader` | `mcp`, `tools`, `tool`, `call`, `capabilities` | Send a request to the MCP server. |
| MCP confirmation | `accept`, `decline`, `cancel`, `answer` | `Accept`, `Decline`, `Cancel`, `Answer` | `accept`, `decline` | Answer the question of a tool. |
| MCP answer | `names`, `definition`, `result`, `structured`, `text`, `request_state` | `Names`, `Definition`, `Result`, `Structured`, `Text`, `RequestState` |  | Read an answer yourself. |
| MCP task | `task`, `cancel_task`, `assert_task_started` | `Task`, `CancelTask`, `AssertTaskStarted` | `call` | Follow work in the queue. |
| MCP checks | `assert_listed`, `assert_not_listed`, `assert_ok`, `assert_structured`, `assert_untrusted`, `assert_input_required`, `assert_input_required_at`, `assert_error_code`, `assert_tool_error` | `AssertListed`, `AssertNotListed`, `AssertOK`, `AssertStructured`, `AssertUntrusted`, `AssertInputRequired`, `AssertInputRequiredAt`, `AssertErrorCode`, `AssertToolError` | `assertJsonPath` | Check an answer of the MCP server. |
| API client | `api`, `index`, `get`, `post`, `patch`, `delete`, `action`, `search`, `openapi`, `run`, `request`, `header`, `json`, `build` | `NewAPI`, `Index`, `Get`, `Post`, `Patch`, `Delete`, `Action`, `Search`, `OpenAPI`, `Run`, `Request`, `WithHeader` | `getJson`, `postJson`, `patchJson`, `deleteJson`, `withHeader` | Send a request to the API. |
| API checks | `assert_problem`, `assert_problem_status`, `assert_precondition_required`, `assert_precondition_failed`, `assert_accepted` | `AssertProblem`, `AssertProblemStatus`, `AssertPreconditionRequired`, `AssertPreconditionFailed`, `AssertRunQueued` | `assertStatus`, `assertJsonPath` | Check an answer of the API. |
| Model | `fake_assistant`, `script`, `release`, `sent`, `assert_sent`, `assert_not_prompted` | `FakeAssistant`, `Script`, `Release`, `Sent`, `AssertSent`, `AssertNotPrompted` | `fakeAssistant`, `script`, `assertPrompted`, `assertNotPrompted`, `assertOffered`, `assertSteps` | Stand in for the AI model. |
| Reply | `Reply::text`, `Reply::call`, `Reply::calls`, `Reply::step`, `Reply::failure`, `Reply::refusal` | `TextReply`, `CallReply`, `CallsReply`, `StepReply`, `FailureReply`, `RefusalReply` | `Reply::text`, `Reply::call`, `andCall`, `Reply::failure` | Write what the model answers. |
| Slow or counted reply | `held`, `usage` | `Held`, `Waited`, `Usage` | `during`, `usage` | Hold a reply, or count its tokens. |
| Conversation | `assistant`, `send`, `approve`, `decline`, `stop`, `follow`, `show`, `conversation`, `in_conversation`, `request_to` | `NewAssistant`, `Send`, `Approve`, `Decline`, `Stop`, `Follow`, `Show`, `Conversation`, `InConversation`, `RequestTo` | `assistant`, `send`, `approve`, `decline`, `stop`, `follow`, `show`, `conversation`, `in`, `request` | Talk to the assistant. |
| Shared page | `share_record`, `share_list`, `share_selection`, `share_form`, `share` | `ShareRecord`, `ShareList`, `ShareSelection`, `ShareForm`, `Share` | `shareRecord`, `shareList`, `shareSelection`, `shareForm`, `share` | Share what the user looks at. |
| Answer | `assert_status`, `assert_text`, `assert_tool_called`, `assert_tool_error`, `assert_proposed`, `assert_nothing_proposed`, `assert_failed`, `assert_waited`, `assert_http_status` | `AssertStatus`, `AssertText`, `AssertToolCalled`, `AssertToolError`, `AssertProposed`, `AssertNothingProposed`, `AssertFailed`, `AssertWaited`, `AssertHTTPStatus` | `assertStatus`, `assertText`, `assertToolCalled`, `assertToolError`, `assertProposed`, `assertNothingProposed`, `assertFailed`, `assertHttpStatus` | Check an answer of the assistant. |
| Read an answer | `text`, `waiting`, `parts`, `chunks`, `http_status` | `Text`, `Waiting` | `text`, `waiting`, `chunks` | Read an answer of the assistant yourself. |
| Screen | `resolve_screen`, `assert_resolved`, `assert_fault` | `ResolveScreen`, `AssertResolved`, `AssertFault`, `AssertScreen` | `resolveScreen`, `assertResolved`, `assertFault` | Check a screen that the assistant draws. |
