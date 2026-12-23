<?php

declare(strict_types=1);

namespace Tests\Samples;

// #region extending/themes/9
use Acme\SoftTheme\SoftTheme;
use Halogen\React\React;
use Halogen\Testing\InteractsWithPanels;
use Orchestra\Testbench\TestCase;

class SoftThemeTest extends TestCase
{
    use InteractsWithPanels;

    public function test_the_theme_conforms(): void
    {
        $this->assertThemeConforms(SoftTheme::make(), React::class);
    }
}
// #endregion extending/themes/9
