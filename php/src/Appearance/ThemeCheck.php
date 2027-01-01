<?php

declare(strict_types=1);

namespace Halogen\Appearance;

use Halogen\Colors;
use Halogen\Http\AssetModules;
use Halogen\PanelDefinition;
use Halogen\Schema\Density;
use Halogen\Schema\ThemeMode;
use Halogen\Theme;
use LogicException;
use RuntimeException;

/**
 * Holds a theme to the version of the theme contract that it follows, and its tokens to the design system's contrast rules
 * over the renderer's stylesheet. `resources/theme-contract.json` and `resources/contrast.json` are `@halogenhq/core`'s.
 *
 * @phpstan-type Contract array{tokens: list<string>, hooks: list<string>}
 * @phpstan-type Contrast array{ratio: int|float, opacity?: float, modes?: list<'dark'|'light'>, pairs: list<array{string, string}>}
 *
 * @internal
 */
final class ThemeCheck
{
    /**
     * @param  list<Stylesheet>  $base  The renderer's.
     * @return list<string>
     */
    public static function problems(Theme $theme, array $base): array
    {
        $files = ThemeFiles::of($theme);
        /** @var array<int, Contract> $contracts */
        $contracts = self::read('theme-contract');

        return [
            ...$files->problems,
            ...isset($contracts[$theme->contract])
                ? self::ofContract($theme->contract, $contracts[$theme->contract], $files->sheets)
                : ["it follows version {$theme->contract} of the theme contract, and this Halogen draws version ".Theme::CONTRACT.'.'],
            ...self::ofContrast([...$base, ...array_values($files->sheets)], $theme->colors),
        ];
    }

    /** @return list<string> The pairs that the panel's own look makes hard to read, or none where it draws the renderer's. */
    public static function ofPanel(PanelDefinition $panel): array
    {
        $look = $panel->look;
        $colors = $look->colors();
        $linked = array_filter([...(new AssetModules($panel))->stylesheetPaths(), ...array_map(public_path(...), $panel->extensions->stylesheets)], is_file(...));
        if ($panel->renderer === null || ($look->theme === null && $look->presets === [] && $linked === [] && $colors->declarations() === [[], []])) {
            return [];
        }
        $base = $look->theme === null ? "{$panel->renderer->directory}/app.css" : public_path($look->theme);
        $read = fn (string $path): Stylesheet => Stylesheet::parse((string) file_get_contents($path));
        $sheets = [
            ...is_file($base) ? [$read($base)] : [],
            ...array_merge([], ...array_map(fn (Theme $theme): array => array_values(ThemeFiles::of($theme)->sheets), array_values($look->presets))),
            ...array_map($read, array_values($linked)),
        ];
        $modes = $look->isModeFixed && $look->mode !== ThemeMode::System ? [$look->mode] : [ThemeMode::Light, ThemeMode::Dark];

        return self::ofContrast($sheets, $colors, $modes);
    }

    /**
     * @param  Contract  $contract
     * @param  array<string, Stylesheet>  $sheets
     * @return list<string>
     */
    private static function ofContract(int $version, array $contract, array $sheets): array
    {
        $problems = [];
        foreach ($sheets as $path => $sheet) {
            foreach (array_diff($sheet->properties, $contract['tokens']) as $token) {
                $problems[] = "{$path} sets {$token}, which isn't a token of version {$version} of the theme contract: set only its tokens.";
            }
            foreach ($sheet->selected as [$kind, $name]) {
                $what = match (true) {
                    $kind === 'attribute' => in_array($name, $contract['hooks'], true) ? null : "the attribute {$name}",
                    $kind === 'class' => $name === 'dark' ? null : "the class .{$name}",
                    $kind === 'id' => "the ID #{$name}",
                    default => "the element {$name}",
                };
                if ($what !== null) {
                    $problems[] = "{$path} selects {$what}, the renderer's own markup: style the root, .dark and the hooks of version {$version} of the theme contract alone.";
                }
            }
        }

        return array_values(array_unique($problems));
    }

    /**
     * @param  list<Stylesheet>  $sheets
     * @param  list<ThemeMode>  $modes
     * @return list<string>
     */
    private static function ofContrast(array $sheets, ?Colors $colors, array $modes = [ThemeMode::Light, ThemeMode::Dark]): array
    {
        /** @var array{rules: list<Contrast>} $contrast */
        $contrast = self::read('contrast');
        $densities = [];
        foreach (array_map(fn (ThemeMode $mode): string => $mode->value, $modes) as $mode) {
            foreach ([Density::Comfortable, Density::Compact] as $density) {
                $tokens = self::tokens($sheets, $colors, $mode === 'dark', $density);
                foreach ($contrast['rules'] as $rule) {
                    if (! in_array($mode, $rule['modes'] ?? [$mode], true)) {
                        continue;
                    }
                    foreach ($rule['pairs'] as [$foreground, $background]) {
                        $ratio = self::contrast($tokens, $foreground, $background, $rule['opacity'] ?? 1.0);
                        $problem = match (true) {
                            is_string($ratio) => "{$ratio} in {$mode} mode",
                            $ratio < $rule['ratio'] => sprintf('--%s on --%s is %.2F:1 in %s mode, under %s:1', $foreground, $background, $ratio, $mode, $rule['ratio']),
                            default => null,
                        };
                        if ($problem !== null) {
                            $densities[$problem][$density->value] = $density->value;
                        }
                    }
                }
            }
        }

        return array_map(fn (string $problem): string => "{$problem} (".implode(' and ', $densities[$problem]).').', array_keys($densities));
    }

    /**
     * The values that the layout computes: the root's, then the density's over them.
     *
     * @internal
     *
     * @param  list<Stylesheet>  $sheets
     * @return array<string, string>
     */
    public static function tokens(array $sheets, ?Colors $colors, bool $isDark, Density $density): array
    {
        $roots = [':root', ':host', ...($isDark ? ['.dark'] : [])];
        $root = $own = [];
        foreach ($sheets as $sheet) {
            foreach ($sheet->rules as ['selectors' => $selectors, 'declarations' => $declarations]) {
                if (array_intersect($selectors, $roots) !== []) {
                    $root = [...$root, ...$declarations];
                }
                if (in_array("[data-halogen-density={$density->value}]", $selectors, true)) {
                    $own = [...$own, ...$declarations];
                }
            }
        }
        [$light, $dark] = $colors?->declarations() ?? [[], []];
        foreach ($isDark ? [...$light, ...$dark] : $light as $declaration) {
            [$name, $value] = explode(':', $declaration, 2);
            $root[$name] = $value;
        }
        $values = array_map(fn (string $value): ?string => self::substitute($root, $value), $root);
        $declared = [...array_filter($values, is_string(...)), ...$own];

        return array_filter([...$values, ...array_map(fn (string $value): ?string => self::substitute($declared, $value), $own)], is_string(...));
    }

    /**
     * Replaces each `var()` with its token or its fallback. Null where the value refers to itself, or to a token that isn't set.
     *
     * @internal
     *
     * @param  array<string, string>  $tokens
     */
    public static function substitute(array $tokens, string $value, int $depth = 0): ?string
    {
        $matches = preg_match('/^(.*?)\bvar(\((?:[^()]++|(?2))*+\))(.*)\z/s', $value, $found);
        if ($matches === false) {
            throw new RuntimeException("A token's value can't be read: ".preg_last_error_msg().'.');
        }
        if ($matches === 0) {
            return str_contains($value, 'var(') ? null : $value;
        }
        if ($depth > 32) {
            return null;
        }
        [$name, $fallback] = [...explode(',', substr($found[2], 1, -1), 2), null];
        $replacement = $tokens[trim((string) $name)] ?? $fallback;
        $replacement = $replacement === null ? null : self::substitute($tokens, trim($replacement), $depth + 1);

        return $replacement === null ? null : self::substitute($tokens, $found[1].$replacement.$found[3], $depth + 1);
    }

    /**
     * WCAG's, of the foreground at the opacity over the background, which lies over the page's where it isn't opaque.
     *
     * @param  array<string, string>  $tokens
     * @return float|string Why there is none.
     */
    private static function contrast(array $tokens, string $foreground, string $background, float $opacity): float|string
    {
        $colors = [];
        foreach ([$background, $foreground, 'background'] as $token) {
            $value = $tokens["--{$token}"] ?? null;
            $color = $value === null ? null : CssColor::read($value);
            if ($color === null) {
                return $value === null ? "--{$token} isn't defined" : "--{$token} is {$value}, which isn't a color that the check reads";
            }
            $colors[] = $color;
        }
        [$below, $above, $page] = $colors;
        $surface = Palette::over($below->toRgb(), $page->toRgb(), $below->alpha);

        return Palette::contrast(Palette::over($above->toRgb(), $surface, $above->alpha * $opacity), $surface);
    }

    private static function read(string $name): mixed
    {
        return json_decode((string) file_get_contents(dirname(__DIR__, 2)."/resources/{$name}.json"), true, flags: JSON_THROW_ON_ERROR)
            ?? throw new LogicException("{$name}.json is empty.");
    }
}
