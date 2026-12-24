<?php

declare(strict_types=1);

namespace App;

use Halogen\React\React;
use Halogen\Renderer;
use Halogen\Svelte\Svelte;
use Halogen\Vue\Vue;

/** What draws the panels: React, or the renderer that `FORGE_RENDERER` names, on which the browser suite runs the same Forge. */
enum ForgeRenderer: string
{
    case React = 'react';
    case Vue = 'vue';
    case Svelte = 'svelte';

    public static function chosen(): self
    {
        return self::from(config()->string('services.demo.renderer'));
    }

    /** @return class-string<Renderer> */
    public function renderer(): string
    {
        return match ($this) {
            self::React => React::class,
            self::Vue => Vue::class,
            self::Svelte => Svelte::class,
        };
    }

    /** The Forge's own components, written for the renderer. */
    public function extensions(): string
    {
        return "{$this->build()}/halogen-extensions/extensions.js";
    }

    /** The renderer's stylesheet, compiled with the utilities of those components. */
    public function theme(): string
    {
        return "{$this->build()}/halogen/theme.css";
    }

    private function build(): string
    {
        return $this === self::React ? '/build' : "/build/{$this->value}";
    }
}
