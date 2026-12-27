<?php

declare(strict_types=1);

namespace Halogen\Appearance;

use Closure;
use Halogen\Colors;
use Halogen\EnvironmentIndicator;
use Halogen\Font;
use Halogen\Http\PublicFile;
use Halogen\Icons\IconDrawings;
use Halogen\Icons\IconSet;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\Map;
use Halogen\Schema\ThemeMode;
use Halogen\Theme;
use Halogen\ThemeColor;

/**
 * What the panel looks like, beside the props that its setters gave.
 *
 * @internal
 */
final class Look
{
    private const array FALLBACKS = [
        'sans' => 'ui-sans-serif, system-ui, sans-serif',
        'mono' => 'ui-monospace, SFMono-Regular, Menlo, monospace',
        'serif' => "ui-serif, Georgia, Cambria, 'Times New Roman', Times, serif",
    ];

    public ?string $favicon = null;

    public ?string $touchIcon = null;

    public bool $hasManifest = false;

    public ?ThemeColor $themeColor = null;

    public ThemeMode $mode = ThemeMode::System;

    public bool $isModeFixed = false;

    public ?Colors $colors = null;

    /** @var array<'sans'|'mono'|'serif', Font> */
    public array $fonts = [];

    /** The path of the host's stylesheet, in place of the renderer's. */
    public ?string $theme = null;

    /** @var array<string, Theme> By ID, in the order that they lie over each other. */
    public private(set) array $presets = [];

    /** @var array<string, IconSet> By ID. */
    public private(set) array $iconSets = [];

    /** @var array<string, Icon|CustomIcon> By the alias of the place. */
    public array $icons = [];

    /** @var (Closure(string): ?EnvironmentIndicator)|null */
    public ?Closure $environment = null;

    /** @var list<string> */
    public private(set) array $problems = [];

    public function layer(Theme $theme): void
    {
        $first = $this->presets[$theme->id] ?? null;
        if ($first !== null && realpath($first->directory) !== realpath($theme->directory)) {
            $this->problems[] = "themePreset(): two themes have the ID [{$theme->id}]. Keep one of them.";
        }
        if ($first === null && $theme->contract !== Theme::CONTRACT) {
            $this->problems[] = "themePreset(): [{$theme->id}] follows version {$theme->contract} of the theme contract, and this Halogen draws version ".Theme::CONTRACT.'. '.($theme->contract < Theme::CONTRACT ? 'Update the theme.' : 'Update Halogen, or take an earlier release of the theme.');
        }
        $this->presets[$theme->id] ??= $theme;
    }

    public function draw(IconSet $set): void
    {
        $first = $this->iconSets[$set->id] ?? null;
        if ($first !== null && $first->drawings !== $set->drawings) {
            $this->problems[] = "iconSet(): two sets have the ID [{$set->id}]. Keep one of them.";
        }
        $this->iconSets[$set->id] ??= $set;
    }

    /** @return array<string, Icon|CustomIcon> The panel's own, over those of its sets. */
    public function icons(): array
    {
        return array_merge([], ...array_map(fn (IconSet $set): array => $set->shown(), array_values($this->iconSets)), ...[$this->icons]);
    }

    public function colors(): Colors
    {
        return array_reduce($this->presets, fn (Colors $colors, Theme $theme): Colors => $colors->with($theme->colors), Colors::make())->with($this->colors);
    }

    /** @return array<string, mixed> The props of the panel that come of the icons and the environment. */
    public function props(): array
    {
        $icons = $this->icons();
        $environment = $this->environment === null ? null : ($this->environment)(app()->environment());
        $drawings = IconDrawings::in($icons);

        $density = array_find(array_reverse($this->presets), fn (Theme $theme): bool => $theme->density !== null)?->density;

        return [
            ...($density === null ? [] : ['density' => $density]),
            ...($icons === [] ? [] : ['icons' => new Map($icons)]),
            ...($drawings === null ? [] : ['iconNodes' => $drawings]),
            ...($environment === null ? [] : ['environment' => $environment->toSchema()]),
        ];
    }

    /** The colors and the fonts, which hold nothing that `Colors` and `Font` didn't check. */
    public function css(): string
    {
        return self::sheet($this->colors(), array_map(fn (string $kind, Font $font): string => "--font-{$kind}:\"{$font->family}\", ".self::FALLBACKS[$kind], array_keys($this->fonts), $this->fonts));
    }

    /** The colors of the panel's own names alone, for a page that takes the rest of its look from elsewhere. */
    public function registeredCss(): string
    {
        return self::sheet($this->colors()->onlyRegistered(), []);
    }

    /** @param list<string> $fonts */
    private static function sheet(Colors $colors, array $fonts): string
    {
        [$light, $dark] = $colors->declarations();
        $root = [...$fonts, ...$light];
        $tones = array_map(fn (string $name): string => ".custom-color-{$name}{".implode(';', array_map(fn (string $shade): string => "--tone{$shade}:var(--custom-{$name}{$shade})", ['', '-foreground', '-text'])).'}', $colors->registered());

        return ($root === [] ? '' : ':root{'.implode(';', $root).'}').($dark === [] ? '' : '.dark{'.implode(';', $dark).'}').implode($tones);
    }

    /** Changes with the stylesheets that take the place of the renderer's, or lie over it. */
    public function version(): string
    {
        $files = [...($this->theme === null ? [] : [public_path($this->theme)]), ...array_map(fn (Theme $theme): string => "{$theme->directory}/".Theme::STYLESHEET, array_values($this->presets))];

        return $files === [] ? '' : hash('xxh64', implode(array_map(PublicFile::hash(...), $files)));
    }

    /** @return list<string> What a deploy's files lack, or what a package's hold that they may not. */
    public function fileProblems(): array
    {
        $problems = [];
        if ($this->theme !== null && ! is_file(public_path($this->theme))) {
            $problems[] = "theme(): [{$this->theme}] isn't in the public directory. Build it first.";
        }
        foreach ($this->presets as $theme) {
            array_push($problems, ...array_map(fn (string $problem): string => "themePreset(): [{$theme->id}]: {$problem}", ThemeFiles::of($theme)->problems));
        }
        foreach ($this->iconSets as $set) {
            array_push($problems, ...array_map(fn (string $rule): string => "iconSet(): [{$set->id}]: ".IconSet::RULES[$rule], $set->problems()));
        }

        return $problems;
    }
}
