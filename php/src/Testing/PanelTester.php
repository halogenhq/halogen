<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Closure;
use Halogen\Accounts\MultiFactor\SecondFactorSession;
use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\BoundActions;
use Halogen\Action\BuiltinAction;
use Halogen\Action\HasDefinition;
use Halogen\Action\Page;
use Halogen\Assistant\Toolboxes;
use Halogen\Http\PageResource;
use Halogen\Http\ResourceActions;
use Halogen\PanelDefinition;
use Halogen\PanelPage;
use Halogen\PanelResources;
use Halogen\Schema\Absent;
use Halogen\Schema\GlobalSearchResult;
use Halogen\Schema\GlobalSearchResultAction;
use Halogen\Schema\GlobalSearchResultDetail;
use Halogen\Schema\GlobalSearchResultGroup;
use Halogen\Schema\RenderHook;
use Halogen\Screens\Fault;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\Tenant;
use Halogen\Transfers\PanelSession;
use Halogen\Widgets\Widget;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Session;
use Illuminate\Testing\TestResponse;
use LogicException;
use PHPUnit\Framework\Assert;
use SensitiveParameter;
use Symfony\Component\HttpFoundation\Response;

/** Sends the requests of the panel's pages as the browser does, as the user whom `actingAs()` names. */
final readonly class PanelTester
{
    /**
     * @internal
     *
     * @param  Closure(string, string, array<mixed>, array<string, string>): TestResponse<Response>  $send
     * @param  Closure(Authenticatable, string): mixed  $signIn
     */
    public function __construct(private PanelDefinition $panel, private (Model&Tenant)|null $tenant, private Closure $send, private Closure $signIn)
    {
        if (($panel->tenant === null) !== ($tenant === null)) {
            throw new LogicException("The [{$panel->id}] panel ".($tenant === null ? 'has tenants: name one, as in `panel(tenant: $team)`.' : 'has no tenants.'));
        }
    }

    /** @param class-string<\Halogen\Resource<*>> $resource */
    public function resource(string $resource): ResourceTester
    {
        $found = PanelResources::build($this->panel, app())[$resource] ?? throw new LogicException("The [{$this->panel->id}] panel has no resource {$resource}.");

        return new ResourceTester($this, $found);
    }

    /** An AI client that connects to the panel's MCP server with the token, which `AccessTokens::create()` makes. */
    public function mcp(#[SensitiveParameter] string $token): McpTester
    {
        return new McpTester($this->send, $this->url('mcp'), $token);
    }

    /** A conversation with the panel's assistant, whose provider `fakeAssistant()` replaces. */
    public function assistant(): AssistantTester
    {
        return new AssistantTester($this->send, $this->url('assistant/conversations'));
    }

    /**
     * Reads a screen as the assistant's `show-screen` does for the user, without a conversation and a provider. A part's
     * `dataUrl` is its path, such as `parts[0]`.
     *
     * @param  array<string, mixed>  $screen  What the tool takes.
     */
    public function resolveScreen(Authenticatable $user, array $screen): ScreenResolution
    {
        return app(PanelSession::class)->within($this->panel, app()->getLocale(), function () use ($user, $screen): ScreenResolution {
            app(CurrentTenant::class)->set($this->tenant);
            Auth::setUser($user);
            $read = app(Toolboxes::class)->of($user)->screens()->read($screen);

            return new ScreenResolution($read->view('', fn (int $part): string => "parts[{$part}]"), array_map(fn (Fault $fault): array => ['path' => $fault->path, 'message' => $fault->message], $read->faults));
        });
    }

    /** A page by its path under the panel, and under the tenant where it has one. */
    public function get(string $path = ''): HalogenPage
    {
        return HalogenPage::from(($this->send)('GET', $this->url($path), [], ['Accept' => 'text/html']));
    }

    /**
     * A list, with the table that a `lazyLoaded()` one asks for after the page.
     *
     * @internal
     */
    public function list(string $path): HalogenPage
    {
        $page = $this->get($path);

        return property_exists($page->props, 'records') ? $page : $page->with($this->reload($path, $page, 'records', 'query', 'groups', 'can', 'recordActions', 'recordIconNodes', 'recordUrls', 'bulkActions', 'recordVersions', 'pageSummaries', 'boardColumns', 'recordParents', 'searchCapped'));
    }

    private function reload(string $path, HalogenPage $page, string ...$props): HalogenPage
    {
        return HalogenPage::from(($this->send)('GET', $this->url($path), [], [
            'X-Inertia' => 'true',
            'X-Inertia-Version' => $page->version,
            'X-Inertia-Partial-Component' => $page->component,
            'X-Inertia-Partial-Data' => implode(',', $props),
        ]));
    }

    /**
     * An action in the header of a page beside the resources, a dashboard or a custom page among them.
     *
     * @param  class-string<PanelPage>  $page
     * @param  class-string<HasDefinition<*, *>>|string  $action
     * @param  array<string, mixed>  $input  What the user enters in its modal.
     * @param  array<string, int|string>  $values  Those that the page's slug holds, as in `['id' => $provider->id]`.
     */
    public function callPageAction(string $page, string $action, array $input = [], array $values = []): PanelResponse
    {
        $path = $this->pathOf($page, $values);

        $answer = $this->write('POST', ltrim("{$path}/actions/", '/').WireNames::action($action), $input, $path);

        return $this->ran($answer, $action, ActionKind::Resource, "{$page} places no action {$action} in its header: add it to headerActions().", fn (ResourceActions $actions): BoundActions => $actions->ofHeader($this->resources()[$page], Page::Index));
    }

    /**
     * Runs an action beside a field of a page's form, as `ResourceTester::callFormAction()` does on a resource's.
     *
     * @param  class-string<PanelPage>  $page
     * @param  class-string<HasDefinition<*, *>>|string  $action
     * @param  array<string, mixed>  $state  The form's.
     * @param  array<string, mixed>  $input  What the user enters in its modal.
     * @return TestResponse<Response>
     */
    public function callPageFormAction(string $page, string $action, array $state = [], array $input = []): TestResponse
    {
        return $this->post("{$this->pathOf($page)}/form-actions/".WireNames::action($action), ['state' => (object) $state, 'input' => (object) $input]);
    }

    /**
     * @param  class-string<PanelPage>  $page
     * @param  array<string, int|string>  $values
     */
    private function pathOf(string $page, array $values = []): string
    {
        $resource = $this->resources()[$page] ?? throw new LogicException("The [{$this->panel->id}] panel has no page {$page}.");
        if (! $resource instanceof PageResource) {
            return $resource->path();
        }
        $names = $resource->address()->names();
        if (array_diff($names, array_keys($values)) !== []) {
            throw new LogicException("The slug of {$page} holds [".implode('], [', $names).'], and each needs its value.');
        }

        return $resource->address()->at(array_map(strval(...), $values));
    }

    /**
     * The groups that the command palette shows for a search.
     *
     * @return list<GlobalSearchResultGroup>
     */
    public function globalSearch(string $search): array
    {
        /** @var list<array{label: string, resource?: string, provider?: string, allResultsUrl?: string, results: list<array{title: string, url: string, details?: list<array{label: string, value: string}>, actions?: list<array{label: string, name: string, url: string, openUrlInNewTab?: bool}>}>}> $groups */
        $groups = $this->fetch('global-search?'.Arr::query(['search' => $search]))->assertOk()->json();

        return array_map(fn (array $group): GlobalSearchResultGroup => new GlobalSearchResultGroup(
            $group['label'],
            array_map(fn (array $result): GlobalSearchResult => new GlobalSearchResult(
                $result['title'],
                $result['url'],
                isset($result['actions']) ? array_map(fn (array $action): GlobalSearchResultAction => new GlobalSearchResultAction($action['label'], $action['name'], $action['url'], $action['openUrlInNewTab'] ?? Absent::Property), $result['actions']) : Absent::Property,
                isset($result['details']) ? array_map(fn (array $detail): GlobalSearchResultDetail => new GlobalSearchResultDetail($detail['label'], $detail['value']), $result['details']) : Absent::Property,
            ), $group['results']),
            $group['allResultsUrl'] ?? Absent::Property,
            $group['provider'] ?? Absent::Property,
            $group['resource'] ?? Absent::Property,
        ), $groups);
    }

    /**
     * What a widget shows on the page at a path, which the browser asks for after the page unless the widget is eager.
     *
     * @param  class-string<Widget<*>>  $widget
     * @return array<mixed>
     */
    public function widgetData(string $widget, string $path = ''): array
    {
        $page = $this->get($path)->assertWidgetVisible($widget);
        $prop = 'widget:'.HalogenPage::nameOf($widget);
        if (! property_exists($page->props, $prop)) {
            $page = $this->reload($path, $page, $prop);
        }
        $data = $page->prop($prop);
        $failed = "The widget [{$widget}] answered nothing: its data failed.{$page->cause()}";
        Assert::assertIsArray($data, $failed);
        // In debug mode the page says why, in place of the data.
        Assert::assertArrayNotHasKey('widgetError', $data, $failed);

        return $data;
    }

    /** @internal */
    public function signIn(Authenticatable $user): void
    {
        // What another user's pages kept, such as the hash of their password.
        Session::flush();
        if ($this->panel->accounts->multiFactor !== null) {
            Session::put(SecondFactorSession::passed($this->panel->guard, $user));
        }
        ($this->signIn)($user, $this->panel->guard);
    }

    /**
     * An address that an answer gave.
     *
     * @internal
     *
     * @return TestResponse<Response>
     */
    public function visit(string $url): TestResponse
    {
        return ($this->send)('GET', $url, [], ['Accept' => 'text/html']);
    }

    /**
     * Checks what a render hook's `propsUsing()` gives its component on the page at a path against the `<name>.schema.json` beside it.
     *
     * @return array<mixed>
     */
    public function assertRenderHookProps(string $component, string $schema, string $path = ''): array
    {
        $page = $this->get($path);
        $hooks = is_array($shown = $page->prop('panel.renderHooks')) ? $shown : [];
        $keys = [];
        foreach ($hooks as $hook) {
            [$place, $key] = [data_get($hook, 'hook'), data_get($hook, 'propsKey')];
            if (data_get($hook, 'component') === $component && is_string($place) && is_string($key)) {
                $keys[$key] = RenderHook::from($place)->isAboveContent();
            }
        }
        Assert::assertNotSame([], $keys, "The page renders no hook of [{$component}] with propsUsing(). Check props() with assertCustomProps().");
        $asked = in_array(false, $keys, true) ? $this->reload($path, $page, 'renderHookProps') : null;
        $props = [];
        foreach ($keys as $key => $isAboveContent) {
            $props[] = $isAboveContent ? data_get($page->props, "pageHookProps.{$key}") : data_get($asked?->props, "renderHookProps.{$key}");
        }
        $props = array_values(array_filter($props, fn (mixed $props): bool => $props !== null));
        Assert::assertNotSame([], $props, "The page isn't one of the resources() of [{$component}].");
        $problems = array_merge(...array_map(fn (mixed $props): array => ContractValidator::describes($schema, $props, "the props of [{$component}]"), $props));
        Assert::assertSame([], $problems, implode("\n", $problems));

        /** @var array<mixed> */
        return json_decode((string) json_encode($props[0]), associative: true);
    }

    /**
     * What a modal or a select fetches.
     *
     * @internal
     *
     * @return TestResponse<Response>
     */
    public function fetch(string $path): TestResponse
    {
        return ($this->send)('GET', $this->url($path), [], ['Accept' => 'application/json']);
    }

    /**
     * @internal
     *
     * @param  array<mixed>  $input
     * @param  string|null  $version  What the write goes over, or `*` for whatever the record holds.
     */
    public function write(string $method, string $path, array $input, string $from, ?string $version = null): PanelResponse
    {
        // The browser showed the toasts of the write before.
        Session::forget('inertia.flash_data');

        return PanelResponse::of(($this->send)($method, $this->url($path), $input, [
            'Accept' => 'text/html, application/xhtml+xml',
            'Referer' => $this->url($from),
            'X-Inertia' => 'true',
            'X-Requested-With' => 'XMLHttpRequest',
            ...($version === null ? [] : ['If-Match' => $version]),
        ]));
    }

    /**
     * The answer to a run of an action. The panel says no more than 404 of one that is listed nowhere, so a test that names
     * its class gets the problem.
     *
     * @internal
     *
     * @param  Closure(ResourceActions): (BoundActions|iterable<BoundAction>)  $listed
     */
    public function ran(PanelResponse $answer, string $action, ActionKind $kind, string $problem, Closure $listed): PanelResponse
    {
        if ($answer->getStatusCode() !== Response::HTTP_NOT_FOUND || ! is_subclass_of($action, HasDefinition::class) && ! is_subclass_of($action, BuiltinAction::class)) {
            return $answer;
        }
        $isListed = app(PanelSession::class)->under($this->panel, $this->tenant, function () use ($listed, $action, $kind): bool {
            $actions = $listed(app(ResourceActions::class));

            return array_any([...($actions instanceof BoundActions ? $actions->all() : $actions)], fn (BoundAction $placed): bool => $placed->kind === $kind && $placed->name === WireNames::action($action));
        });

        return $isListed ? $answer : throw new LogicException($problem);
    }

    /**
     * What the form asks as the user types: 204, or the errors of the fields that `$only` names.
     *
     * @internal
     *
     * @param  array<mixed>  $input
     * @param  list<string>  $only
     */
    public function validate(string $method, string $path, array $input, array $only): PanelResponse
    {
        return PanelResponse::of(($this->send)($method, $this->url($path), $input, [
            'Accept' => 'application/json',
            'Precognition' => 'true',
            ...($only === [] ? [] : ['Precognition-Validate-Only' => implode(',', $only)]),
        ]));
    }

    /**
     * @internal
     *
     * @param  array<mixed>  $input
     * @return TestResponse<Response>
     */
    public function post(string $path, array $input): TestResponse
    {
        return ($this->send)('POST', $this->url($path), $input, ['Accept' => 'application/json']);
    }

    /**
     * @internal
     *
     * @return TestResponse<Response>
     */
    public function delete(string $path): TestResponse
    {
        return ($this->send)('DELETE', $this->url($path), [], ['Accept' => 'application/json']);
    }

    /**
     * The file of a link that a write answered.
     *
     * @internal
     *
     * @return TestResponse<Response>
     */
    public function download(string $url): TestResponse
    {
        return ($this->send)('GET', $url, [], []);
    }

    /**
     * @internal
     *
     * @return array<class-string, \Halogen\Resource<Model>>
     */
    public function resources(): array
    {
        return PanelResources::build($this->panel, app());
    }

    private function url(string $path): string
    {
        $path = rtrim($path, '/');

        return $this->tenant === null ? $this->panel->url($path) : $this->panel->tenantUrl($this->tenant, $path);
    }
}
