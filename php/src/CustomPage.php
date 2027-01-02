<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Http\PageResource;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;

/** A page that a component of the host's own draws in the panel's shell. */
abstract class CustomPage extends PanelPage
{
    /** The name that the asset module registers the component under. */
    abstract public function component(): string;

    /**
     * The record that `ability()` is asked of, on a page whose slug holds a value, as in `providers/{id}`. It is asked before
     * the props, each handler and each action, and a page without the record is a 404:
     * `return Provider::query()->whereKey($request->route('id'))->first();`. A panel with tenants looks among the tenant's own.
     */
    public function abilityRecord(Request $request): ?Model
    {
        return null;
    }

    /**
     * What the values of the slug match, as a route's `where()` takes it: `['id' => '[0-9]+']`. Any other text is a 404.
     *
     * @return array<string, string>
     */
    public function where(): array
    {
        return [];
    }

    /**
     * What the component gets. It may ask for these alone again, with another query string.
     *
     * @return array<string, mixed>
     */
    public function props(Request $request): array
    {
        return [];
    }

    /**
     * The invokable controllers that the component posts to, by their place under the page's URL, as in
     * `['move-meetup' => MoveMeetup::class]`. Each runs for those whom the page's ability allows.
     *
     * @return array<string, class-string>
     */
    public function handlers(): array
    {
        return [];
    }

    /** The URL of one of `handlers()`, at the values of the page that the request is for. */
    final public static function handlerUrl(string $handler): string
    {
        $resources = app(PanelResources::class);
        $shown = request()->route('resource');
        $shown = is_string($shown) ? $resources->get($shown) : null;

        return $resources->url($shown instanceof PageResource && $shown->page instanceof static ? $shown : $resources->get(static::class), "handler.{$handler}", isAbsolute: true);
    }
}
