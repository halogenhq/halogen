<?php

declare(strict_types=1);

namespace Halogen;

use Composer\InstalledVersions;
use Halogen\Accounts\LoginTrail;
use Halogen\Accounts\RecentLogin;
use Halogen\Accounts\SendEmailVerificationNotification;
use Halogen\ActivityLog\LogSecurityEvents;
use Halogen\Ai\OAuth\OAuthLimits;
use Halogen\Api\ApiLimits;
use Halogen\Broadcasting\WriteAnnouncer;
use Halogen\Console\ActionMakeCommand;
use Halogen\Console\CacheCommand;
use Halogen\Console\ClearCommand;
use Halogen\Console\ClusterMakeCommand;
use Halogen\Console\ComponentMakeCommand;
use Halogen\Console\DashboardMakeCommand;
use Halogen\Console\DoctorCommand;
use Halogen\Console\ExporterMakeCommand;
use Halogen\Console\ForgetUserCommand;
use Halogen\Console\ImporterMakeCommand;
use Halogen\Console\InstallCommand;
use Halogen\Console\LangCommand;
use Halogen\Console\McpCommand;
use Halogen\Console\McpToolCommand;
use Halogen\Console\OpenApiCommand;
use Halogen\Console\PageMakeCommand;
use Halogen\Console\PluginMakeCommand;
use Halogen\Console\PruneCommand;
use Halogen\Console\RelationManagerMakeCommand;
use Halogen\Console\ResourceMakeCommand;
use Halogen\Console\SsrCommand;
use Halogen\Console\ThemeMakeCommand;
use Halogen\Console\UserMakeCommand;
use Halogen\Console\WidgetMakeCommand;
use Halogen\DevMcp\DevServer;
use Halogen\Http\Controllers\CspReportController;
use Halogen\Http\LiveRequests;
use Halogen\Http\RootView;
use Halogen\Security\SecurityLog;
use Halogen\Support\JsonFiles;
use Halogen\Support\OpenSpout;
use Illuminate\Auth\Events\Login;
use Illuminate\Auth\Listeners\SendEmailVerificationNotification as Listener;
use Illuminate\Console\Scheduling\Event as ScheduledTask;
use Illuminate\Console\Scheduling\Schedule;
use Illuminate\Foundation\Console\AboutCommand;
use Illuminate\Foundation\Http\Middleware\ConvertEmptyStringsToNull;
use Illuminate\Foundation\Http\Middleware\TrimStrings;
use Illuminate\Http\Request;
use Illuminate\Log\Context\Events\ContextHydrated;
use Illuminate\Routing\Router;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\RateLimiter;
use Illuminate\Support\Facades\View;
use Illuminate\Support\ServiceProvider;
use Laravel\Mcp\Facades\Mcp;
use Symfony\Component\HttpKernel\Exception\HttpExceptionInterface;

final class HalogenServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->app->bind(Listener::class, SendEmailVerificationNotification::class);
        $this->app->singleton(OpenSpout::class, fn (): OpenSpout => OpenSpout::installed());
    }

    public function boot(): void
    {
        // Resolved here, it's of the worker under Octane, and not of each request.
        $this->app->make(JsonFiles::class);
        $this->loadViewsFrom(dirname(__DIR__).'/resources/views', 'halogen');
        View::composer('halogen::app', RootView::class);
        RateLimiter::for(LiveRequests::LIMITER, LiveRequests::limit(...));
        RateLimiter::for(ApiLimits::OF_NETWORK, ApiLimits::ofNetwork(...));
        RateLimiter::for(ApiLimits::OF_METADATA, ApiLimits::ofMetadata(...));
        RateLimiter::for(ApiLimits::OF_USER, ApiLimits::ofUser(...));
        RateLimiter::for(ApiLimits::OF_SEARCH, ApiLimits::ofSearch(...));
        RateLimiter::for(OAuthLimits::OF_TOKENS, OAuthLimits::ofTokens(...));
        RateLimiter::for(OAuthLimits::OF_REGISTRATIONS, OAuthLimits::ofRegistrations(...));
        RateLimiter::for(CspReportController::LIMITER, CspReportController::limit(...));
        $this->listen(Login::class, RecentLogin::class);
        $this->listen(Login::class, LoginTrail::class);
        $this->listen(ContextHydrated::class, CarriedPanel::class);
        $this->listen(WriteAnnouncer::EVENTS, WriteAnnouncer::class);
        $this->listen(LogSecurityEvents::EVENTS, LogSecurityEvents::class);
        $this->listen(SecurityLog::EVENTS, SecurityLog::class);
        $this->callAfterResolving(Schedule::class, $this->schedule(...));
        // A field trims its own text, unless it says otherwise.
        // A stored block's empty text isn't null, which its class may refuse.
        ConvertEmptyStringsToNull::skipWhen(fn (Request $request): bool => $request->isMethod('POST') && $this->isNamed($request, 'halogen.*.block-preview'));
        TrimStrings::skipWhen(fn (Request $request): bool => ! $request->isMethodSafe() && $this->takesForm($request));
        if ($this->app->runningInConsole()) {
            $this->commands([ActionMakeCommand::class, CacheCommand::class, ClearCommand::class, ClusterMakeCommand::class, ComponentMakeCommand::class, DashboardMakeCommand::class, DoctorCommand::class, ExporterMakeCommand::class, ForgetUserCommand::class, ImporterMakeCommand::class, InstallCommand::class, LangCommand::class, OpenApiCommand::class, PageMakeCommand::class, PluginMakeCommand::class, PruneCommand::class, RelationManagerMakeCommand::class, ResourceMakeCommand::class, SsrCommand::class, ThemeMakeCommand::class, UserMakeCommand::class, WidgetMakeCommand::class]);
            $this->optimizes('halogen:cache', 'halogen:clear', 'halogen');
            AboutCommand::add('Halogen', $this->about(...));
            $this->publishes([dirname(__DIR__).'/stubs' => $this->app->basePath('stubs/halogen')], 'halogen-stubs');
            $this->publishesMigrations([dirname(__DIR__).'/database/ai' => $this->app->databasePath('migrations')], 'halogen-ai-migrations');
            foreach (['halogen-migrations' => '2026_12_23_000000_create_halogen_import_rows_table', 'halogen-activity-log-migrations' => '2026_12_23_000000_create_halogen_activity_log_table', 'halogen-discussions-migrations' => '2026_12_23_000000_create_halogen_discussion_messages_table', 'halogen-discussion-mutes-migrations' => '2027_01_01_000000_create_halogen_discussion_mutes_table', 'halogen-collaboration-migrations' => '2026_12_23_000000_create_halogen_collaboration_drafts_table', 'halogen-assistant-migrations' => '2026_12_24_000000_create_halogen_conversations_tables', 'halogen-saved-views-migrations' => '2026_01_01_000000_create_halogen_saved_views_table', 'halogen-dashboard-layouts-migrations' => '2026_12_27_000000_create_halogen_dashboard_layouts_table'] as $tag => $migration) {
                $file = "migrations/{$migration}.php";
                $this->publishesMigrations([dirname(__DIR__)."/database/{$file}" => $this->app->databasePath($file)], $tag);
            }
            $this->serveDevelopment();
        }
    }

    /**
     * The dispatcher makes a listener from the application that booted, which under Octane isn't the request's.
     *
     * @param  class-string|list<class-string>  $events
     * @param  class-string  $listener
     */
    private function listen(string|array $events, string $listener): void
    {
        Event::listen($events, fn (object $event): mixed => app()->call("{$listener}@handle", ['event' => $event]));
    }

    /** What the panels run on the application's schedule. */
    private function schedule(Schedule $schedule): void
    {
        $prune = $schedule->command('halogen:prune')->hourly()->onOneServer();
        // An application that schedules the command itself says when it runs.
        $prune->skip(fn (): bool => array_any($schedule->events(), fn (ScheduledTask $task): bool => $task !== $prune && str_contains($task->command ?? '', 'halogen:prune')));
    }

    /** @return array<string, mixed> */
    private function about(Panels $panels, JsonFiles $files): array
    {
        $panels = $panels->all();

        return array_filter([
            'Version' => InstalledVersions::getPrettyVersion('halogen/halogen'),
            'Panels' => implode(', ', array_column($panels, 'id')),
            'Renderer' => implode(', ', array_unique(array_filter(array_map(fn (PanelDefinition $panel): ?string => $panel->renderer?->id, $panels)))),
            'Cache' => AboutCommand::format($files->isCached(), console: fn (mixed $isCached): string => $isCached ? '<fg=green;options=bold>CACHED</>' : '<fg=yellow;options=bold>NOT CACHED</>'),
        ]);
    }

    // An application in production has neither the command nor the server.
    private function serveDevelopment(): void
    {
        if (class_exists(Mcp::class) && DevServer::isOpen()) {
            Mcp::local(DevServer::HANDLE, DevServer::class);
            $this->commands([McpCommand::class, McpToolCommand::class]);
        }
    }

    private function takesForm(Request $request): bool
    {
        return $this->isNamed($request, 'halogen.*.store', 'halogen.*.update', 'halogen.*-action', 'halogen.*.form-state', 'halogen.*.block-preview');
    }

    private function isNamed(Request $request, string ...$names): bool
    {
        try {
            return $this->app->make(Router::class)->getRoutes()->match($request)->named(...$names);
        } catch (HttpExceptionInterface) {
            return false;
        }
    }
}
