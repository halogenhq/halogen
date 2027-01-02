<?php

declare(strict_types=1);

namespace Halogen\Doctor;

use Halogen\Ai\ProgramProblems;
use Halogen\Ai\ServerAddress;
use Halogen\Appearance\ThemeCheck;
use Halogen\AssetModule;
use Halogen\Assistant\AssistantProblems;
use Halogen\Broadcasting\ReverbServer;
use Halogen\Files\Uploads;
use Halogen\HookNames;
use Halogen\Http\PageResource;
use Halogen\Http\PolicyMethods;
use Halogen\Http\ServerRendering;
use Halogen\I18n\Catalogs;
use Halogen\InvalidDeclarations;
use Halogen\PanelChecks;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Plugin;
use Halogen\Relations\RelationManagers;
use Halogen\Resource;
use Halogen\Support\JsonFiles;
use Halogen\Support\PackageVersion;
use Halogen\Transfers\TransferProblems;
use Illuminate\Contracts\Container\BindingResolutionException;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Storage;
use LogicException;
use RuntimeException;
use Throwable;
use TypeError;

/**
 * A panel against the migrated database, its disk and what production needs: what `halogen:doctor` reports, and the
 * readiness route answers with.
 *
 * @phpstan-type PluginReport array{id: string, name: class-string<Plugin>, version: string|null, schema: int, assetModules: list<array{module: string, renderer: string|null}>}
 * @phpstan-type ResourceReport array{slug: string, policy: list<array{ability: string, method: string}>, findings: list<Finding>, growth?: non-empty-list<string>}
 * @phpstan-type PanelReport array{id: string, findings: list<Finding>, plugins: list<PluginReport>, themes: list<array{id: string, contract: int}>, iconSets: list<array{id: string}>, contrast?: non-empty-list<string>, resources: list<ResourceReport>, untranslated?: non-empty-list<array{locale: string, words: non-empty-list<string>}>}
 *
 * @internal
 */
final readonly class Checkup
{
    public function __construct(private Application $app, private PanelChecks $checks, private Panels $panels, private PolicyMethods $methods, private UntranslatedWords $words, private JsonFiles $files, private TransferProblems $transfers, private ServerRendering $rendering, private Catalogs $catalogs, private RelationManagers $managers) {}

    /** @return list<string> What the database lacks of what the panel reads, or else why its disk takes no file. */
    public function blockers(PanelDefinition $panel): array
    {
        $blockers = array_filter($this->declared($panel, PanelResources::build($panel, $this->app)), fn (Finding $finding): bool => $finding->isBlocker);

        return array_values(array_map(fn (Finding $finding): string => $finding->text, $blockers === [] ? $this->disk($panel) : $blockers));
    }

    /** @return array{panels: list<PanelReport>, problems: int} */
    public function reports(): array
    {
        $reports = array_map($this->report(...), $this->panels->all());

        $findings = array_merge(...array_map(fn (array $report): array => [...$report['findings'], ...array_merge(...array_column($report['resources'], 'findings'))], $reports));

        return ['panels' => $reports, 'problems' => count(array_filter($findings, fn (Finding $finding): bool => ! $finding->isChoice))];
    }

    /** @return PanelReport */
    private function report(PanelDefinition $panel): array
    {
        $resources = PanelResources::build($panel, $this->app);
        $untranslated = $this->words->of($panel);
        $contrast = ThemeCheck::ofPanel($panel);

        return [
            'id' => $panel->id,
            'findings' => [...$this->declared($panel, $resources), ...$this->disk($panel), ...self::choices($panel), ...$this->settings($panel, $resources), ...array_map(fn (string $problem): Finding => new Finding($problem), [...$this->catalogs->unspoken($panel), ...$this->catalogs->misfilled($panel)]), ...self::assistant($panel, $resources), ...$this->workbooks($resources)],
            'plugins' => array_map(fn (Plugin $plugin): array => self::plugin($panel, $plugin), array_values($panel->plugins->all)),
            'themes' => array_values(array_map(fn ($theme): array => ['id' => $theme->id, 'contract' => $theme->contract], $panel->look->presets)),
            'iconSets' => array_values(array_map(fn ($set): array => ['id' => $set->id], $panel->look->iconSets)),
            ...($contrast === [] ? [] : ['contrast' => $contrast]),
            'resources' => $this->resources($resources, $panel->tenant),
            ...($untranslated === [] ? [] : ['untranslated' => $untranslated]),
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
    private static function choices(PanelDefinition $panel): array
    {
        return array_map(fn (string $text): Finding => new Finding($text, isChoice: true), array_keys(array_filter([
            "`withoutHistoryEncryption()` lets a browser's history restore the pages a user saw after they log out." => ! $panel->security->encryptsHistory,
            "`allowPublicFilesDisk()` lets anyone with a link download the uploads, exports, failed import rows and actions' files." => $panel->security->allowsPublicFilesDisk,
        ])));
    }

    /**
     * @param  array<class-string, \Halogen\Resource<Model>>  $resources
     * @return list<Finding>
     */
    private function settings(PanelDefinition $panel, array $resources): array
    {
        $published = $panel->renderer === null ? '' : "vendor/halogen-{$panel->renderer->id}";
        $isStale = $panel->renderer !== null && is_file(public_path("{$published}/manifest.json")) && hash_file('xxh128', public_path("{$published}/manifest.json")) !== hash_file('xxh128', "{$panel->renderer->directory}/manifest.json");
        $isProduction = ! $this->app->environment('local', 'testing');
        $uncached = array_keys(array_filter([
            'config' => ! $this->app->configurationIsCached(),
            'events' => ! $this->app->eventsAreCached(),
            'routes' => ! $this->app->routesAreCached(),
            'halogen' => ! $this->files->isCached(),
        ]));
        $address = ServerAddress::url('');
        $queue = config()->string('queue.default');
        $mailer = config()->string('mail.default');
        $cache = config()->string('cache.default');
        $connection = config('broadcasting.default');
        $broadcaster = is_string($connection) ? $connection : 'null';
        $accounts = $panel->accounts;
        $mails = $panel->collaboration->discussionMail !== [] || $accounts->resetsPasswords() || $accounts->verifiesEmail || $accounts->verifiesEmailChanges || $accounts->multiFactor?->email !== null;

        return array_map(fn (string $text): Finding => new Finding($text), [...($isProduction ? StorageLinks::problems($resources) : []), ...array_keys(array_filter([
            "The files of the panel in [public/{$published}] belong to another release: run `php artisan vendor:publish --tag=halogen-assets --force`." => $isStale,
            'The application has no cache of ['.implode('], [', $uncached).'], which each request builds again: run `php artisan optimize` in each release.' => $isProduction && $uncached !== [],
            "`bootstrap/ssr` lacks this build's pages, which `ssr()` renders on the server, so the browser draws them: run `php artisan halogen:ssr`, then start its server again." => $panel->rendersOnServer && config()->boolean('inertia.ssr.enabled') && ! $this->rendering->isWritten($panel),
            '`APP_DEBUG` is on, so an error shows its details to whoever meets it: set it to `false`.' => $isProduction && config()->boolean('app.debug'),
            "The default cache store [{$cache}] keeps nothing, so no login is throttled, and a queued action says that it didn't run: set `CACHE_STORE` to a store that the servers share, such as `database`." => $isProduction && in_array(config("cache.stores.{$cache}.driver"), ['array', 'null'], true),
            "The default queue [{$queue}] is `sync`, so queued actions, exports, imports and notifications run inside the request." => $isProduction && config("queue.connections.{$queue}.driver") === 'sync',
            "The default mailer [{$mailer}] sends nothing, so nobody gets the panel's emails: set `MAIL_MAILER` to one that delivers." => $isProduction && $mails && in_array(config("mail.mailers.{$mailer}.transport"), ['array', 'log'], true),
            "`APP_URL` is [{$address}], and apps connect to the panel's servers at that address alone: set it to the public one, with `https`." => $isProduction && ($panel->programs->mcp !== null || $panel->programs->oauth !== null) && ! str_starts_with($address, 'https://'),
            'The sessions live in a cookie, which browsers keep only up to 4 KB, so what a write flashes can be lost: set `SESSION_DRIVER` to a store on the server, such as `database`.' => $isProduction && config('session.driver') === 'cookie',
            "`broadcasting()` is on, and the default broadcast connection [{$broadcaster}] names no Reverb server, so lists poll and no page gets a broadcast notification: set `BROADCAST_CONNECTION=reverb` and the `REVERB_*` settings." => $isProduction && $panel->isBroadcasting && ReverbServer::of($panel) === null,
        ]))]);
    }

    /**
     * @param  array<class-string, \Halogen\Resource<Model>>  $resources
     * @return list<Finding>
     */
    private function workbooks(array $resources): array
    {
        $problem = $this->transfers->workbooks($resources);

        return $problem === null ? [] : [new Finding("The panel's imports refuse a workbook: {$problem}")];
    }

    /**
     * @param  array<class-string, \Halogen\Resource<Model>>  $resources
     * @return list<Finding>
     */
    private static function assistant(PanelDefinition $panel, array $resources): array
    {
        return array_map(fn (string $problem): Finding => new Finding($problem), array_values(array_filter([
            AssistantProblems::unconfigured($panel),
            ProgramProblems::hidden($panel),
            self::isClosedToAi($panel, $resources)
                ? 'Every resource of the panel is closed to AI, so the assistant and MCP clients read no record: return `AiAccess::read()` from the `ai()` of each resource that they may read, or open all of them with `resourcesUsing(fn (Resource $resource, ResourceAdditions $additions) => $additions->openToAi())`.'
                : null,
        ])));
    }

    /**
     * Whether the panel has an assistant or an MCP server that opens no action, and resources that all stay closed to it.
     *
     * @param  array<class-string, \Halogen\Resource<Model>>  $resources
     */
    private static function isClosedToAi(PanelDefinition $panel, array $resources): bool
    {
        $resources = array_filter($resources, fn (Resource $resource): bool => ! $resource instanceof PageResource && $resource->lens() === null);

        return in_array([], [$panel->assistant?->actions, $panel->programs->mcp?->actions], true)
            && $resources !== []
            && ! array_any($resources, fn (Resource $resource): bool => $resource->resolveAi()->isOpen());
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
            $hasTable = $resource->recordStore() === null && $model->getConnection()->getSchemaBuilder()->hasTable($model->getTable());
            $inspection = $hasTable ? new TableInspection($resource, $tenants) : null;
            $growth = $inspection?->growth() ?? [];
            $reports[] = [
                'slug' => $resource->slug(),
                'policy' => $this->methods->ofResource($resource),
                'findings' => [...$inspection?->findings() ?? [], ...$this->hookNames($resource)],
                ...($growth === [] ? [] : ['growth' => $growth]),
            ];
        }

        return $reports;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<Finding>
     */
    private function hookNames(Resource $resource): array
    {
        $advice = HookNames::advice($resource, $resource->model());
        try {
            foreach ($this->managers->of($resource) as $one) {
                array_push($advice, ...HookNames::advice($one->manager, $one->related()));
            }
        } catch (LogicException|TypeError|BindingResolutionException) {
            // The boot check says which manager it is.
        }

        return array_map(fn (string $text): Finding => new Finding($text, isChoice: true), $advice);
    }

    /** @return PluginReport */
    private static function plugin(PanelDefinition $panel, Plugin $plugin): array
    {
        $modules = array_filter($panel->assetModules, fn (AssetModule $module): bool => $module->plugin === $plugin->id());

        return [
            'id' => $plugin->id(),
            'name' => $plugin::class,
            'version' => PackageVersion::holding($plugin),
            'schema' => $plugin->schema(),
            'assetModules' => array_values(array_map(fn (AssetModule $module): array => ['module' => $module->url, 'renderer' => $module->renderer], $modules)),
        ];
    }
}
