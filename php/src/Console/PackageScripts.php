<?php

declare(strict_types=1);

namespace Halogen\Console;

use stdClass;

/**
 * What adding scripts does to a `package.json`, in its own indentation.
 *
 * @internal
 */
final readonly class PackageScripts
{
    /** The commands after which `public/build` holds the application's own files. */
    private const array BUILDS = ['vite build', 'vite build --ssr', 'vp build', 'vp build --ssr', 'npm run build:halogen', 'npm run build:halogen-theme'];

    /**
     * @param  list<string>  $added
     * @param  list<string>  $chained  The builds that run the panel's too.
     * @param  list<string>  $unchained  Those that a person has to change.
     * @param  list<string>  $installed
     */
    private function __construct(public string $contents, public array $added, public array $chained, public array $unchained, private array $installed) {}

    /**
     * @param  array<string, string>  $scripts
     * @param  string|null  $build  The one of them that each build of the application runs at its end, since Vite empties `public/build`.
     */
    public static function add(?string $source, array $scripts, ?string $build): self
    {
        $manifest = $source === null ? (object) ['private' => true, 'type' => 'module'] : json_decode($source, flags: JSON_THROW_ON_ERROR);
        $held = $manifest instanceof stdClass ? $manifest->scripts ?? new stdClass : null;
        if (! $manifest instanceof stdClass || ! $held instanceof stdClass) {
            return new self((string) $source, [], [], $build === null ? [] : ['build'], []);
        }
        $installed = array_map(strval(...), array_keys([...(array) ($manifest->dependencies ?? []), ...(array) ($manifest->devDependencies ?? [])]));
        if (in_array('vite-plus', $installed, true)) {
            // Vite+ takes the place of the `vite` package, and has its commands as `vp`.
            $scripts = preg_replace('/^vite /', 'vp ', $scripts);
        }
        $written = array_filter((array) $held, is_string(...));
        [$chained, $unchained] = $build === null ? [[], []] : self::chain($written, $build);
        $added = array_diff_key($scripts, (array) $held);
        $contents = (string) $source;
        if ($chained !== [] || $added !== []) {
            $manifest->scripts = (object) [...(array) $held, ...$chained, ...$added];
            $contents = self::encode($manifest, (string) $source);
        }

        return new self($contents, array_keys($added), array_keys($chained), $unchained, $installed);
    }

    /**
     * @param  list<string>  $packages
     * @return list<string> Those that the manifest lacks: installing one that it has would move it to another version.
     */
    public function missing(array $packages): array
    {
        return array_values(array_diff(array_unique($packages), $this->installed));
    }

    /**
     * @param  array<string>  $scripts
     * @return array{array<string, string>, list<string>}
     */
    private static function chain(array $scripts, string $build): array
    {
        $run = "npm run {$build}";
        [$chained, $unchained] = [[], []];
        foreach (['build', 'build:ssr'] as $name) {
            $script = $scripts[$name] ?? null;
            if ($script === null) {
                if ($name === 'build') {
                    $chained[$name] = $run;
                }

                continue;
            }
            $commands = array_map(trim(...), explode('&&', $script));
            if (in_array($build, preg_split('/\s+/', $script) ?: [], true) || ($name !== 'build' && in_array('npm run build', $commands, true))) {
                continue;
            }
            if (in_array(end($commands), self::BUILDS, true)) {
                $chained[$name] = "{$script} && {$run}";
            } else {
                $unchained[] = $name;
            }
        }

        return [$chained, $unchained];
    }

    private static function encode(stdClass $manifest, string $source): string
    {
        $json = json_encode($manifest, JSON_THROW_ON_ERROR | JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
        $indent = preg_match('/^\{\R([ \t]+)/', $source, $found) === 1 ? $found[1] : '    ';

        return preg_replace_callback('/^(?: {4})+/m', fn (array $spaces): string => str_repeat($indent, intdiv(strlen($spaces[0]), 4)), $json)."\n";
    }
}
