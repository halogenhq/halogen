<?php

declare(strict_types=1);

namespace Halogen\Tests;

use Halogen\Tests\Fixtures\Festival\RosterPanelProvider;
use Halogen\Tests\Fixtures\Newsroom\Editor;
use Laravel\Ai\AiServiceProvider;

/** A panel whose programs write lists that hold files. */
abstract class RosterTestCase extends WireTestCase
{
    public Editor $editor;

    public string $token;

    protected function setUp(): void
    {
        parent::setUp();
        $this->editor = self::editor('admin');
        $this->token = self::token($this->editor, 'roster');
    }

    protected function getPackageProviders($app): array
    {
        return [AiServiceProvider::class, ...parent::getPackageProviders($app), RosterPanelProvider::class];
    }
}
