<?php

declare(strict_types=1);

namespace Halogen\Doctor;

use Composer\InstalledVersions;
use Halogen\AssetModule;
use Halogen\Files\Uploads;
use Halogen\Http\PageResource;
use Halogen\Http\ResourceAccess;
use Halogen\InvalidDeclarations;
use Halogen\PanelChecks;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Plugin;
use Halogen\Support\JsonFiles;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Storage;
use ReflectionClass;
use RuntimeException;
use Throwable;

/**
 * A panel against the migrated database, its disk and what production needs: what `halogen:doctor` reports, and the
 * readiness route answers with.
 *
 * @phpstan-type PluginReport array{id: string, name: class-string<Plugin>, version: string|null, schema: int, assetModules: list<array{module: string, renderer: string|null}>}
 * @phpstan-type ResourceReport array{slug: string, policy: list<array{ability: string, method: string}>, findings: list<Finding>}
 * @phpstan-type PanelReport array{id: string, findings: list<Finding>, plugins: list<PluginReport>, themes: list<array{id: string, contract: int}>, iconSets: list<array{id: string}>, resources: list<ResourceReport>, untranslated: list<array{locale: string, words: non-empty-list<string>}>}
 *
 * @internal
 */
final readonly class Checkup
{
    public function __construct(private Application $app, private PanelChecks $checks, private ResourceAccess $access, private UntranslatedWords $words, private JsonFiles $files) {}

    /** Whether the database has what the panel reads, and its disk takes a file. */
    public function isReady(PanelDefinition $panel): bool
    {
        return ! array_any($this->declared($panel, PanelResources::build($panel, $this->app)), fn (Finding $finding): bool => $finding->isBlocker)
            && $this->disk($panel) === [];
    }

    /** @return PanelReport */
    public function report(PanelDefinition $panel): array
    {
        $resources = PanelResources::build($panel, $this->app);

        return [
            'id' => $panel->id,
            'findings' => [...$this->declared($panel, $resources), ...$this->disk($panel), ...$this->settings($panel)],
            'plugins' => array_map(fn (Plugin $plugin): array => self::plugin($panel, $plugin), array_values($panel->plugins->all)),
            'themes' => array_values(array_map(fn ($theme): array => ['id' => $theme->id, 'contract' => $theme->contract], $panel->look->presets)),
            'iconSets' => array_values(array_map(fn ($set): array => ['id' => $set->id], $panel->look->iconSets)),
            'resources' => $this->resources($resources, $panel->tenant),
            'untranslated' => $this->words->of($panel),
        ];
    }

    /**
     * @param  array<class-string, \Halogen\Resource<Model>>  $resources
     * @return list<Finding>
     */
    private function declared(PanelDefinition $panel, array $resources): array
    {
        $blockers = $this->checks->tables($panel, $resources);
        try {
            $this->checks->run($panel, $resources, withSchema: true);
        } catch (InvalidDeclarations $invalid) {
            $blockers = [...$blockers, ...$invalid->missing];

            return array_map(fn (string $problem): Finding => new Finding($problem, in_array($problem, $blockers, true)), $invalid->problems);
        }

        return [];
    }

    /** @return list<Finding> */
    private function disk(PanelDefinition $panel): array
    {
        $path = Uploads::DIRECTORY.'/doctor-probe';
        try {
            $disk = Storage::disk($panel->filesDisk);
            if (! $disk->put($path, '') || ! $disk->delete($path)) {
                throw new RuntimeException("The disk [{$panel->filesDisk}] took no file.");
            }
        } catch (Throwable $error) {
            // It may hold the disk's credentials, which only the log keeps.
            report($error);

            return [new Finding("The disk [{$panel->filesDisk}], where the panel's uploads wait, can't be written to: the application's log has the error.", isBlocker: true)];
        }

        return [];
    }

    /** @return list<Finding> */
    private function settings(PanelDefinition $panel): array
    {
        $published = public_path("vendor/halogen-{$panel->renderer->id}/manifest.json");
        $isStale = is_file($published) && hash_file('xxh128', $published) !== hash_file('xxh128', "{$panel->renderer->directory}/manifest.json");
        $isProduction = ! $this->app->environment('local', 'testing');
        $uncached = array_keys(array_filter([
            'config' => ! $this->app->configurationIsCached(),
            'events' => ! $this->app->eventsAreCached(),
            'routes' => ! $this->app->routesAreCached(),
            'halogen' => ! $this->files->isCached(),
        ]));
        $queue = config()->string('queue.default');
        $mailer = config()->string('mail.default');
        $mails = $panel->discussionMail !== [] || $panel->accounts->resetsPasswords() || $panel->accounts->verifiesEmail;

        return array_map(fn (string $text): Finding => new Finding($text), array_keys(array_filter([
            "The files of the panel in [public/vendor/halogen-{$panel->renderer->id}] belong to another release: run `php artisan vendor:publish --tag=halogen-assets --force`." => $isStale,
            'The application has no cache of ['.implode('], [', $uncached).'], which each request builds again: run `php artisan optimize` in each release.' => $isProduction && $uncached !== [],
            "The default queue [{$queue}] is `sync`, so queued actions, exports, imports and notifications run inside the request." => $isProduction && config("queue.connections.{$queue}.driver") === 'sync',
            "The default mailer [{$mailer}] sends nothing, so nobody gets the panel's emails: set `MAIL_MAILER` to one that delivers." => $isProduction && $mails && in_array(config("mail.mailers.{$mailer}.transport"), ['array', 'log'], true),
            'The sessions live in a cookie, which browsers keep only up to 4 KB, so what a write flashes can be lost: set `SESSION_DRIVER` to a store on the server, such as `database`.' => $isProduction && config('session.driver') === 'cookie',
        ])));
    }

    /**
     * @param  array<class-string, \Halogen\Resource<Model>>  $resources
     * @param  class-string<Model>|null  $tenants
     * @return list<ResourceReport>
     */
    private function resources(array $resources, ?string $tenants): array
    {
        $reports = [];
        foreach ($resources as $resource) {
            if ($resource instanceof PageResource || $resource->lens() !== null) {
                continue;
            }
            $model = new ($resource->model());
            $hasTable = $model->getConnection()->getSchemaBuilder()->hasTable($model->getTable());
            $reports[] = [
                'slug' => $resource->slug(),
                'policy' => $this->access->methods($resource),
                'findings' => $hasTable ? (new TableInspection($resource, $tenants))->findings() : [],
            ];
        }

        return $reports;
    }

    /** @return PluginReport */
    private static function plugin(PanelDefinition $panel, Plugin $plugin): array
    {
        $modules = array_filter($panel->assetModules, fn (AssetModule $module): bool => $module->plugin === $plugin->id());

        return [
            'id' => $plugin->id(),
            'name' => $plugin::class,
            'version' => self::version($plugin),
            'schema' => $plugin->schema(),
            'assetModules' => array_values(array_map(fn (AssetModule $module): array => ['module' => $module->url, 'renderer' => $module->renderer], $modules)),
        ];
    }

    /** That of the Composer package whose directory holds the plugin's class, or null for one of the application's own. */
    private static function version(Plugin $plugin): ?string
    {
        $file = (string) (new ReflectionClass($plugin))->getFileName();
        $holder = null;
        $length = 0;
        foreach (InstalledVersions::getInstalledPackages() as $package) {
            $path = InstalledVersions::getInstallPath($package);
            $path = $path === null ? false : realpath($path);
            if ($path !== false && str_starts_with($file, $path.DIRECTORY_SEPARATOR) && strlen($path) > $length) {
                [$holder, $length] = [$package, strlen($path)];
            }
        }

        return $holder === null || $holder === InstalledVersions::getRootPackage()['name'] ? null : InstalledVersions::getPrettyVersion($holder);
    }
}
