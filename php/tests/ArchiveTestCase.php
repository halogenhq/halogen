<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\HalogenServiceProvider;
use Halogen\Tests\Fixtures\Archive\ArchivePanelProvider;
use Halogen\Tests\Fixtures\Archive\PaperResource;
use Halogen\Tests\Fixtures\Archive\ReadingPanelProvider;
use Halogen\Tests\Fixtures\Providers\AppServiceProvider;
use Illuminate\Support\Facades\Storage;
use Inertia\ServiceProvider;

/** Two panels of the same records, which hold files on a private disk and on a public one. */
abstract class ArchiveTestCase extends PanelTestCase
{
    public const string PDF = "%PDF-1.4\n1 0 obj\n<<>>\nendobj\ntrailer\n<<>>\n%%EOF\n";

    public const string SVG = '<svg xmlns="http://www.w3.org/2000/svg"><script>alert(1)</script></svg>';

    protected function setUp(): void
    {
        parent::setUp();
        Storage::fake('local');
        Storage::fake('public');
        PaperResource::$fails = false;
    }

    protected function getPackageProviders($app): array
    {
        return [ServiceProvider::class, HalogenServiceProvider::class, AppServiceProvider::class, ArchivePanelProvider::class, ReadingPanelProvider::class];
    }
}
