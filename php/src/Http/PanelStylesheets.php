<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelDefinition;

/**
 * The application's own stylesheets, which follow the panel's and the asset modules'.
 *
 * @internal
 */
final readonly class PanelStylesheets
{
    /** @var list<string> */
    private array $paths;

    public function __construct(PanelDefinition $panel)
    {
        $this->paths = array_values(array_unique($panel->extensions->stylesheets));
    }

    /** Changes with each file. */
    public function version(): string
    {
        return $this->paths === [] ? '' : hash('xxh64', implode(array_map(fn (string $path): string => PublicFile::hash(public_path($path)), $this->paths)));
    }

    /** @return list<string> */
    public function urls(): array
    {
        return array_map(fn (string $path): string => PublicFile::versionedUrl($path, public_path($path)), $this->paths);
    }

    /** @return list<string> */
    public function problems(): array
    {
        $problems = [];
        foreach ($this->paths as $path) {
            if (preg_match('~^/(?!/)[^?#\\\\\s]+\.css$~D', $path) !== 1 || in_array('..', explode('/', $path), true)) {
                $problems[] = "stylesheet(): [{$path}] is no stylesheet of the public directory, such as `/build/print.css`. The panel's policy loads none from another site.";
            } elseif (! is_file(public_path($path))) {
                $problems[] = "stylesheet(): [{$path}] isn't in the public directory. Build it first.";
            }
        }

        return $problems;
    }
}
