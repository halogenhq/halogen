<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Action\BuiltinAction;
use Halogen\Action\HasDefinition;
use Halogen\Action\UrlAction;
use Halogen\Authorization\AbilityList;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Panels;
use PHPUnit\Framework\Assert;

/**
 * The actions that the application's panels declare, whoever sees them.
 *
 * @internal
 */
final class DeclaredActions
{
    private const array BUILTIN = ['associate', 'attach', 'create', 'delete', 'detach', 'dissociate', 'edit', 'export', 'force-delete', 'impersonate', 'import', 'replicate', 'restore', 'view'];

    /** @param UrlAction|class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    public static function named(UrlAction|string $action, ?string $slug = null): string
    {
        $name = WireNames::action($action);
        if (in_array($name, self::BUILTIN, true) || is_string($action) && is_subclass_of($action, HasDefinition::class)) {
            return $name;
        }
        $declared = array_map(fn (PanelDefinition $panel): array => app(AbilityList::class, ['panel' => $panel, 'resources' => PanelResources::build($panel, app())])->actionNames(), app(Panels::class)->all());
        $everywhere = array_merge([], ...array_map(fn (array $names): array => array_merge([], ...array_values($names)), $declared));
        $own = $slug === null ? [] : array_merge([], ...array_column($declared, $slug));
        $names = array_unique($own === [] ? $everywhere : $own);
        sort($names);
        Assert::assertContains($name, $everywhere, ($own === [] ? 'The panel' : "The {$slug} resource")." declares no action {$name}: it has ".implode(', ', $names).'.');

        return $name;
    }
}
