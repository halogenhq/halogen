<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Academy\AcademyPanelProvider;
use Halogen\Tests\Fixtures\Academy\CourseLessons;
use Halogen\Tests\Fixtures\Academy\CourseResource;
use Halogen\Tests\Fixtures\Academy\LessonResource;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Illuminate\Support\Facades\Storage;
use Inertia\ServiceProvider;

/** A panel whose tenants keep their deleted courses, each with its lessons. */
abstract class AcademyTestCase extends PanelTestCase
{
    protected function setUp(): void
    {
        parent::setUp();
        Storage::fake('local');
        CourseResource::$table = CourseResource::$lens = LessonResource::$table = CourseLessons::$table = null;
    }

    protected function defineDatabaseMigrations(): void
    {
        parent::defineDatabaseMigrations();
        $this->loadMigrationsFrom(dirname(__DIR__).'/database/migrations');
    }

    protected function defineEnvironment($app): void
    {
        parent::defineEnvironment($app);
        config(['auth.providers.users.model' => Editor::class, 'app.debug' => true]);
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, AppServiceProvider::class, AcademyPanelProvider::class];
    }
}
