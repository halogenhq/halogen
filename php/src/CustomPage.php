<?php

declare(strict_types=1);

namespace Halogen;

use Illuminate\Http\Request;

/** A page that a component of the host's own draws in the panel's shell. */
abstract class CustomPage extends PanelPage
{
    /** The name that the asset module registers the component under. */
    abstract public function component(): string;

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

    final public static function handlerUrl(string $handler): string
    {
        $resources = app(PanelResources::class);

        return $resources->url($resources->get(static::class), "handler.{$handler}", isAbsolute: true);
    }
}
