<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Closure;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Widgets\Widget;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Session;
use Illuminate\Testing\TestResponse;
use LogicException;
use PHPUnit\Framework\Assert;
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
    public function __construct(private PanelDefinition $panel, private ?Model $tenant, private Closure $send, private Closure $signIn)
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

    /** A page by its path under the panel, and under the tenant where it has one. */
    public function get(string $path = ''): HalogenPage
    {
        return HalogenPage::from(($this->send)('GET', $this->url($path), [], ['Accept' => 'text/html']));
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
            $page = HalogenPage::from(($this->send)('GET', $this->url($path), [], [
                'X-Inertia' => 'true',
                'X-Inertia-Version' => $page->version,
                'X-Inertia-Partial-Component' => $page->component,
                'X-Inertia-Partial-Data' => $prop,
            ]));
        }
        $data = $page->prop($prop);
        Assert::assertIsArray($data, "The widget [{$widget}] answered nothing: its data failed.");

        return $data;
    }

    /** @internal */
    public function signIn(Authenticatable $user): void
    {
        // What another user's pages kept, such as the hash of their password.
        Session::flush();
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
     */
    public function write(string $method, string $path, array $input, string $from): PanelResponse
    {
        // The browser showed the toasts of the write before.
        Session::forget('inertia.flash_data');

        return PanelResponse::of(($this->send)($method, $this->url($path), $input, [
            'Accept' => 'text/html, application/xhtml+xml',
            'Referer' => $this->url($from),
            'X-Inertia' => 'true',
            'X-Requested-With' => 'XMLHttpRequest',
        ]));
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

    private function url(string $path): string
    {
        return $this->panel->url(rtrim(($this->tenant === null ? '' : WireNames::key($this->tenant).'/').$path, '/'));
    }
}
