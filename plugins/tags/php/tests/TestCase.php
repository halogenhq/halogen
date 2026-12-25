<?php

declare(strict_types=1);

namespace Halogen\Tags\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tags\TagsServiceProvider;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Support\ServiceProvider;
use Inertia\ServiceProvider as InertiaServiceProvider;
use Laravel\Mcp\Server\McpServiceProvider;
use Laravel\Sanctum\SanctumServiceProvider;
use Orchestra\Testbench\Attributes\WithMigration;
use Orchestra\Testbench\TestCase as Testbench;
use Spatie\Tags\Tag;
use Spatie\Tags\TagsServiceProvider as SpatieServiceProvider;
use Spatie\Translatable\TranslatableServiceProvider;

#[WithMigration('laravel', 'notifications')]
abstract class TestCase extends Testbench
{
    use InteractsWithPanels, RefreshDatabase;

    /**
     * @param  Application  $app
     * @return list<class-string<ServiceProvider>>
     */
    protected function getPackageProviders($app): array
    {
        return [
            InertiaServiceProvider::class,
            HalogenServiceProvider::class,
            SanctumServiceProvider::class,
            McpServiceProvider::class,
            TranslatableServiceProvider::class,
            SpatieServiceProvider::class,
            TagsServiceProvider::class,
            AdminPanelProvider::class,
            NewsroomPanelProvider::class,
        ];
    }

    protected function defineDatabaseMigrations(): void
    {
        foreach (['migrations', 'ai'] as $directory) {
            $this->loadMigrationsFrom(__DIR__."/../../../vendor/halogen/halogen/database/{$directory}");
        }
        $this->loadMigrationsFrom(__DIR__.'/migrations');
    }

    /** @param Application $app */
    protected function defineEnvironment($app): void
    {
        $config = $app->make('config');
        $config->set('auth.providers.users.model', Member::class);
        $config->set('cache.default', 'array');
    }

    protected function topic(string $name): Tag
    {
        return $this->tag($name, 'topic');
    }

    protected function tag(string $name, ?string $type): Tag
    {
        return Tag::query()->create(['name' => ['en' => $name], 'type' => $type]);
    }

    protected function meetup(string $title, Tag ...$tags): Meetup
    {
        $meetup = Meetup::query()->create(['title' => $title]);

        return $meetup->attachTags($tags);
    }
}
