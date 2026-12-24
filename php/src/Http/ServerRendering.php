<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\I18n\Catalogs;
use Halogen\PanelDefinition;
use Halogen\Schema\PageComponent;
use Illuminate\Filesystem\Filesystem;
use Illuminate\Support\Facades\Vite;
use Inertia\Ssr\BundleDetector;
use Inertia\Ssr\SsrState;

/**
 * The panels' pages on Inertia's SSR server, and the files that it renders them with.
 *
 * @internal
 *
 * @phpstan-type Panels array{messages: array<string, array<string, string>>, versions: list<string>}
 */
final readonly class ServerRendering
{
    // A guest's page holds a password or a secret, and the error page has to show without the server.
    private const array PAGES = [
        PageComponent::Dashboard,
        PageComponent::PagesShow,
        PageComponent::ResourcesIndex,
        PageComponent::ResourcesCreate,
        PageComponent::ResourcesEdit,
        PageComponent::ResourcesView,
        PageComponent::ResourcesRelated,
        PageComponent::ActivityIndex,
    ];

    // An application with pages of its own has its own server, which hands the panels' to `halogen.js`.
    private const string PANELS_ALONE = "import { serve } from './halogen.js';\n\nawait serve();\n";

    public function __construct(private Catalogs $catalogs, private BundleDetector $servers, private Filesystem $files) {}

    /**
     * Whether the server drew the page, which `@inertia` then prints.
     *
     * @param  array{component: string, props: array<string, mixed>}  $page
     */
    public static function draws(PanelDefinition $panel, array $page): bool
    {
        // While Vite runs, Inertia asks it for each page, and it has the application's alone.
        return $panel->rendersOnServer && in_array(PageComponent::tryFrom($page['component']), self::PAGES, true) && ! Vite::isRunningHot()
            && app(SsrState::class)->setPage($page)->dispatch() !== null;
    }

    /**
     * @param  list<PanelDefinition>  $panels
     * @return bool Whether the application keeps a server of its own.
     */
    public function write(string $module, array $panels): bool
    {
        $this->files->ensureDirectoryExists($this->path(''));
        $this->files->copy($module, $this->path('halogen.js'));
        $this->files->put($this->path('halogen.json'), json_encode($this->describe($panels), JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE), lock: true);
        $server = $this->server();
        if ($server === null) {
            $this->files->put($this->path('app.js'), self::PANELS_ALONE);
        }

        return $server !== null && $this->files->get($server) !== self::PANELS_ALONE;
    }

    /** Whether the files that `write()` left are of this build. */
    public function isWritten(PanelDefinition $panel): bool
    {
        $module = $panel->renderer?->serverModule;
        if ($module === null || $this->server() === null || ! is_file($this->path('halogen.js')) || ! is_file($this->path('halogen.json')) || hash_file('xxh128', $module) !== hash_file('xxh128', $this->path('halogen.js'))) {
            return false;
        }
        /** @var Panels $written */
        $written = $this->files->json($this->path('halogen.json'), JSON_THROW_ON_ERROR);
        $now = $this->describe([$panel]);

        return array_diff_key($now['messages'], $written['messages']) === [] && array_diff($now['versions'], $written['versions']) === [];
    }

    /**
     * @param  list<PanelDefinition>  $panels
     * @return Panels
     */
    private function describe(array $panels): array
    {
        $messages = [];
        foreach ($panels as $panel) {
            foreach ($this->catalogs->all($panel) as $catalog) {
                $messages[SharedPanel::catalogUrl($panel, $catalog)] = $catalog->messages;
            }
        }

        return ['messages' => $messages, 'versions' => array_values(array_unique(array_map(AssetVersion::of(...), $panels)))];
    }

    /** The file that `inertia:start-ssr` runs, unless it is one that the browser loads. */
    private function server(): ?string
    {
        $server = $this->servers->detect();

        return $server === null || dirname($server) === public_path('js') ? null : $server;
    }

    private function path(string $file): string
    {
        return base_path("bootstrap/ssr/{$file}");
    }
}
