<?php

declare(strict_types=1);

namespace Halogen\Console;

use Closure;
use Composer\InstalledVersions;
use Halogen\Ai\ServerAddress;
use Halogen\Doctor\Analysis;
use Halogen\HalogenServiceProvider;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Halogen\Renderer;
use Illuminate\Console\Command;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\QueryException;
use Illuminate\Filesystem\Filesystem;
use Illuminate\Support\ServiceProvider;
use Illuminate\Support\Str;
use Laravel\Ai\AiManager;
use Laravel\Sanctum\PersonalAccessToken;

use function Laravel\Prompts\confirm;
use function Laravel\Prompts\select;

final class InstallCommand extends Command
{
    use ReadsText, ResolvesStubs;

    protected $signature = 'halogen:install
    {panel=admin : The panel\'s ID in kebab case, which is also its path}
    {--agents : Also writes the skill that tells a coding agent how a panel is written, and prints its server\'s command}
    {--notifications : Shows a bell with the messages that the application keeps for each user}
    {--activity-log : Keeps who changed which record}
    {--saved-views : Keeps the views that each user saves of a list}
    {--dashboard-layouts : Keeps how each user arranges the dashboards}
    {--discussions : Keeps the discussions of records and pages, which need the notifications}
    {--collaboration : Keeps the drafts of the rich editors that several people write in together}
    {--ai : Lets users make access tokens for AI clients and scripts}
    {--assistant : Gives the panel an assistant, and keeps its conversations and screens. Needs laravel/ai}
    {--renderer= : What draws the panel: react, vue, svelte or the class of another renderer}';

    protected $description = 'Create an admin panel';

    private const string SKILL = 'skills/halogen-development/SKILL.md';

    private const array RENDERERS = ['react' => 'React', 'vue' => 'Vue', 'svelte' => 'Svelte'];

    public function handle(Filesystem $files, Analysis $analysis): int
    {
        $id = $this->textArgument('panel');
        if (preg_match('/^[a-z][a-z0-9]*(-[a-z0-9]+)*$/D', $id) !== 1) {
            $this->components->error("The panel's ID [{$id}] isn't in kebab case, such as admin.");

            return self::FAILURE;
        }
        $name = Str::studly($id);
        $path = $this->laravel->path("Providers/{$name}PanelProvider.php");
        $isInstalled = $files->exists($path);
        if ($this->option('agents')) {
            $this->agents($files);
            if ($isInstalled) {
                return self::SUCCESS;
            }
        }
        if ($this->option('assistant') && ! class_exists(AiManager::class)) {
            $this->components->error('The assistant runs on Laravel AI: run [composer require laravel/ai].');

            return self::FAILURE;
        }
        if ($this->option('ai') && ! class_exists(PersonalAccessToken::class)) {
            $this->components->error('The access tokens are Laravel Sanctum\'s: run [composer require laravel/sanctum].');

            return self::FAILURE;
        }
        $hasNotifications = $this->option('notifications') || $this->option('discussions');
        $setters = array_map(fn (string $setter): string => '->'.$setter.(str_ends_with($setter, ')') ? '' : '()'), array_keys(array_filter([
            'databaseNotifications' => $hasNotifications,
            'activityLog' => $this->option('activity-log'),
            'discussions' => $this->option('discussions'),
            'discussionMutes' => $this->option('discussions'),
            'collaborationDrafts' => $this->option('collaboration'),
            'accessTokens' => $this->option('ai'),
            'savedViews' => $this->option('saved-views'),
            'dashboardLayouts' => $this->option('dashboard-layouts'),
            'assistant(Assistant::make()->provider(config()->string(\'ai.default\')))' => $this->option('assistant'),
            'screens' => $this->option('assistant'),
        ])));
        $provider = "{$this->laravel->getNamespace()}Providers\\{$name}PanelProvider";
        if (! $isInstalled && ! $this->panel($files, $id, $provider, $path, $setters)) {
            return self::FAILURE;
        }
        $this->analysis($files, $analysis);
        if ($hasNotifications) {
            // It refuses a table that a migration creates already.
            $this->callSilently('make:notifications-table') === self::SUCCESS
                ? $this->components->info('The migration of the [notifications] table created.')
                : $this->components->warn('The [notifications] table has a migration, which stays as it is.');
        }
        foreach (array_filter(['saved-views', 'dashboard-layouts', 'activity-log', 'discussions', 'collaboration', 'ai', 'assistant'], fn (string $kept): bool => $this->option($kept) === true) as $kept) {
            $this->publish($files, $kept);
        }
        if (($hasNotifications || $this->option('ai')) && $this->hasTextKeys($id)) {
            $this->components->warn('The keys of your users are text: write `uuidMorphs` or `ulidMorphs` in place of `morphs` in the migrations of '.implode(' and ', array_filter([$hasNotifications ? 'the notifications' : null, $this->option('ai') ? 'the access tokens' : null])).'.');
        }

        if ($isInstalled) {
            $shown = Str::after($path, $this->laravel->basePath().DIRECTORY_SEPARATOR);
            $this->components->warn("[{$shown}] exists, and stays as it is.");
            if ($setters !== []) {
                $this->components->bulletList(['Add to the panel: '.implode('', $setters)]);
            }

            return self::SUCCESS;
        }
        $keeps = array_any(['notifications', 'activity-log', 'saved-views', 'dashboard-layouts', 'discussions', 'collaboration', 'ai', 'assistant'], fn (string $kept): bool => $this->option($kept) === true);
        $this->components->info('Your panel is ready. Next:');
        $steps = [...($keeps || ! $this->hasUsersTable() ? ['migrate'] : []), 'make:halogen-user'.($id === 'admin' ? '' : " --panel={$id}"), 'serve'];
        foreach ($steps as $index => $step) {
            $this->line('  '.($index + 1).". php artisan {$step}");
        }
        $this->newLine();
        $this->line('  Then open '.ServerAddress::opened($id));
        $this->line('  Docs: https://halogenhq.dev/php/docs/0.x/getting-started/quickstart');
        if (config('database.connections.'.config()->string('database.default').'.driver') === 'pgsql') {
            $this->line('  The search needs an extension of PostgreSQL: https://halogenhq.dev/php/docs/0.x/reference/databases#turning-on-accents-in-postgresql');
        }
        // Boost installs the skill itself.
        if ($files->isDirectory($this->laravel->basePath('.agents/skills')) && ! $files->exists($this->laravel->basePath('.agents/'.self::SKILL)) && ! InstalledVersions::isInstalled('laravel/boost')) {
            $this->line('  For your coding agent: php artisan halogen:install'.($id === 'admin' ? '' : " {$id}").' --agents');
        }
        $this->newLine();

        return self::SUCCESS;
    }

    /** How to write a feature's migrations, which stay as they are where the application has them. */
    public static function publishing(PanelDefinition $panel, string $kept): string
    {
        return 'run `php artisan halogen:install '.($panel->id === 'admin' ? '' : "{$panel->id} ")."--{$kept}`, then `php artisan migrate`.";
    }

    private function publish(Filesystem $files, string $kept): void
    {
        $tags = ["halogen-{$kept}-migrations", ...($kept === 'discussions' ? ['halogen-discussion-mutes-migrations'] : [])];
        $missing = array_values(array_filter($tags, fn (string $tag): bool => ! $this->isPublished($files, $tag)));
        if ($missing === []) {
            $this->components->warn("The migrations for --{$kept} exist, and stay as they are.");

            return;
        }
        $this->callSilently('vendor:publish', ['--tag' => $missing]);
        $this->components->info("The migrations for --{$kept} published.");
    }

    // Published again a migration takes another date, and creates its table twice. One of the application's that names the
    // table, as one that renamed it does, comes after its creation.
    private function isPublished(Filesystem $files, string $tag): bool
    {
        /** @var list<string> $own */
        $own = $files->glob($this->laravel->databasePath('migrations/*.php'));
        foreach (ServiceProvider::pathsToPublish(HalogenServiceProvider::class, $tag) as $from => $to) {
            /** @var list<string> $migrations */
            $migrations = $files->isDirectory($from) ? $files->glob("{$from}/*.php") : [$from];
            foreach ($migrations as $migration) {
                $name = preg_replace('/^[\d_]+_/', '', basename($migration));
                $table = Str::match('/^create_(.+)_tables?\.php$/', (string) $name);
                if (array_any($own, fn (string $file): bool => str_ends_with($file, "_{$name}") || str_contains($files->get($file), "'{$table}'"))) {
                    return true;
                }
            }
        }

        return false;
    }

    private function hasTextKeys(string $id): bool
    {
        $panel = array_find(app(Panels::class)->all(), fn (PanelDefinition $panel): bool => $panel->id === $id);
        $user = $panel?->userModel() ?? $this->user();

        return is_a($user, Model::class, true) && (new $user)->getKeyType() === 'string';
    }

    private function hasUsersTable(): bool
    {
        $user = $this->user();
        try {
            return is_a($user, Model::class, true) && (new $user)->getConnection()->getSchemaBuilder()->hasTable((new $user)->getTable());
        } catch (QueryException) {
            // No database yet, which `migrate` offers to create.
            return false;
        }
    }

    /** @param list<string> $setters */
    private function panel(Filesystem $files, string $id, string $provider, string $path, array $setters): bool
    {
        $renderer = $this->renderer();
        if ($renderer === null) {
            return false;
        }
        $user = $this->user();
        $name = Str::studly($id);
        $this->write($files, $path, 'panel-provider', [
            '{{ namespace }}' => Str::beforeLast($provider, '\\'),
            '{{ class }}' => class_basename($provider),
            '{{ rendererClass }}' => $renderer,
            '{{ renderer }}' => class_basename($renderer),
            '{{ userClass }}' => $user,
            '{{ imports }}' => $this->option('assistant') ? "use Halogen\\Assistant\\Assistant;\n" : '',
            '{{ user }}' => class_basename($user),
            '{{ ability }}' => "open-{$id}",
            '{{ directory }}' => $name,
            '{{ id }}' => $id,
            '{{ setters }}' => implode('', array_map(fn (string $setter): string => "\n            {$setter}", $setters)),
        ]);
        if (! ServiceProvider::addProviderToBootstrapFile($provider, $this->laravel->getBootstrapProvidersPath())) {
            $this->components->warn("Register [{$provider}] with the application's other providers.");
        }
        $this->write($files, $this->laravel->basePath("tests/Feature/{$name}PanelTest.php"), 'panel-test', [
            '{{ class }}' => "{$name}PanelTest",
            '{{ id }}' => $id,
        ]);

        return true;
    }

    /** @return class-string<Renderer>|null */
    private function renderer(): ?string
    {
        $name = $this->textOption('renderer');
        if ($name === null && $this->input->isInteractive()) {
            $name = select('Which renderer draws the panel?', self::RENDERERS, hint: 'They look the same. Your own components use the one you pick.');
        }
        if (! is_string($name)) {
            $this->components->error('Name what draws the panel with --renderer: react, vue or svelte.');

            return null;
        }
        $known = self::RENDERERS[$name] ?? null;
        $class = $known === null ? ltrim($name, '\\') : "Halogen\\{$known}\\{$known}";
        if (! is_a($class, Renderer::class, true)) {
            $this->components->error("[{$name}] is no renderer: pass react, vue or svelte, or a class that implements ".Renderer::class.'.');

            return null;
        }

        return $class;
    }

    private function user(): string
    {
        $provider = config()->string('auth.guards.'.config()->string('auth.defaults.guard').'.provider');
        $user = config("auth.providers.{$provider}.model");

        return is_string($user) ? $user : "{$this->laravel->getNamespace()}Models\\User";
    }

    /** @param array<string, string> $replace */
    private function write(Filesystem $files, string $path, string $stub, array $replace = []): void
    {
        $this->create($files, $path, fn (): string => $this->sortImports(strtr($files->get($this->stubPath($stub)), $replace)));
    }

    /** @param Closure(): string $contents */
    private function create(Filesystem $files, string $path, Closure $contents): void
    {
        $shown = Str::after($path, $this->laravel->basePath().DIRECTORY_SEPARATOR);
        if ($files->exists($path)) {
            $this->components->warn("[{$shown}] exists, and stays as it is.");

            return;
        }
        $files->ensureDirectoryExists(dirname($path));
        $files->put($path, $contents());
        $this->components->info("[{$shown}] created.");
    }

    // The skill that Boost installs, for an application without it.
    private function agents(Filesystem $files): void
    {
        $this->create($files, $this->laravel->basePath('.agents/'.self::SKILL), fn (): string => $files->get(dirname(__DIR__, 2).'/resources/boost/'.self::SKILL));
        $this->components->bulletList([
            ...(InstalledVersions::isInstalled('laravel/mcp') ? [] : ['Install what the development server runs on with [composer require --dev laravel/mcp].']),
            'Register the server [halogen] with your coding agent, to start from the application\'s root: [php artisan halogen:mcp].',
        ]);
    }

    private function analysis(Filesystem $files, Analysis $analysis): void
    {
        if (! $analysis->isInstalled()) {
            $isWanted = $this->input->isInteractive() && confirm('Install Larastan, so that PHPStan checks the name and the type of each column?');
            if (! $isWanted || ! $analysis->install($this->output)) {
                array_map($this->components->warn(...), $analysis->problems());

                return;
            }
        }
        if ($analysis->configurations() === []) {
            $this->write($files, $this->laravel->basePath('phpstan.neon'), $analysis->findsExtensions() ? 'phpstan-installed' : 'phpstan');
        } else {
            array_map($this->components->warn(...), $analysis->problems());
        }
    }
}
