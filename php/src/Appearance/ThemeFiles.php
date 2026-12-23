<?php

declare(strict_types=1);

namespace Halogen\Appearance;

use Halogen\Theme;

/**
 * A theme's stylesheets, and why the panel can't serve what they load.
 *
 * @internal
 */
final class ThemeFiles
{
    /** @var array<string, true> */
    private array $read = [];

    /** @var list<string> */
    public private(set) array $problems = [];

    /** @var array<string, Stylesheet> By their paths, each after those that it imports. */
    public private(set) array $sheets = [];

    private function __construct(private readonly Theme $theme) {}

    public static function of(Theme $theme): self
    {
        $files = new self($theme);
        is_file("{$theme->directory}/".Theme::STYLESHEET)
            ? $files->read(Theme::STYLESHEET)
            : $files->problems[] = '['.$theme->directory.'] has no '.Theme::STYLESHEET.'. Ship the build with the package.';

        return $files;
    }

    private function read(string $file): void
    {
        if (isset($this->read[$file])) {
            return;
        }
        $this->read[$file] = true;
        $sheet = Stylesheet::parse((string) file_get_contents("{$this->theme->directory}/{$file}"));
        foreach ($sheet->loads as [$url, $directive]) {
            $problem = match (true) {
                $url === '', $url[0] === '#' => null,
                stripos($url, 'data:') === 0 => $directive === 'img-src' ? null : "The panel's policy takes no data: URL in {$directive}: ship the file with the theme.",
                preg_match('~^(?://|[a-z][a-z0-9+.-]*:)~i', $url) === 1 => "The panel's policy takes no other site's in {$directive}: ship the file with the theme.",
                $url[0] === '/' => "That is the application's public directory, which has no file of the theme: name it relative to {$file}.",
                default => $this->local($file, $url, $directive),
            };
            if ($problem !== null) {
                $this->problems[] = "{$file} loads [".mb_strimwidth($url, 0, 80, '...')."]. {$problem}";
            }
        }
        $this->sheets[$file] = $sheet;
    }

    private function local(string $from, string $url, string $directive): ?string
    {
        $parts = [];
        foreach (explode('/', dirname($from).'/'.preg_replace('/[?#].*/s', '', $url)) as $part) {
            if ($part === '..' && array_pop($parts) === null) {
                return 'It lies outside the theme.';
            }
            if (! in_array($part, ['', '.', '..'], true)) {
                $parts[] = $part;
            }
        }
        $file = implode('/', $parts);
        if (! is_file("{$this->theme->directory}/{$file}")) {
            return "The theme has no {$file}.";
        }
        if ($directive === 'style-src') {
            $this->read($file);
        }

        return null;
    }
}
