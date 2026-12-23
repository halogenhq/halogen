<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Declarations;
use Halogen\I18n\Catalogs;
use Halogen\InvalidDeclarations;
use Halogen\PanelResources;
use Halogen\Panels;
use PHPUnit\Framework\Assert;

trait InteractsWithPanels
{
    /** Checks each resource of the panel against its model, its policy and the migrated database. */
    public static function assertPanelBoots(string $panel = 'admin'): void
    {
        $problems = '';
        try {
            $definition = app(Panels::class)->get($panel);
            app(Declarations::class)->checkWithSchema(PanelResources::build($definition, app()), $definition->tenant, app(Catalogs::class)->problems($definition), $definition->filesDisk);
        } catch (InvalidDeclarations $invalid) {
            $problems = $invalid->getMessage();
        }
        Assert::assertSame('', $problems, $problems);
    }
}
