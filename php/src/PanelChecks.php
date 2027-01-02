<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Accounts\AccountProblems;
use Halogen\Accounts\AccountResource;
use Halogen\ActivityLog\ActivityProblems;
use Halogen\Ai\ProgramProblems;
use Halogen\Assistant\AssistantProblems;
use Halogen\Attributes\AttributeProblems;
use Halogen\Authorization\AbilityList;
use Halogen\Collaboration\CollaborationProblems;
use Halogen\Eloquent\SearchExtension;
use Halogen\Eloquent\UserTable;
use Halogen\Form\Field;
use Halogen\GlobalSearch\PaletteProblems;
use Halogen\Http\AssetModules;
use Halogen\Http\DashboardLayouts;
use Halogen\Http\ListViews;
use Halogen\Http\PanelStylesheets;
use Halogen\Http\RenderHooks;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Http\UserNotifications;
use Halogen\I18n\Catalogs;
use Halogen\I18n\TranslationProblems;
use Halogen\Navigation\NavigationProblems;
use Halogen\Relations\RelationManagers;
use Halogen\Tenancy\TenancyProblems;
use Halogen\Transfers\TransferProblems;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;

/**
 * Every check of what a panel declares.
 *
 * @internal
 */
final readonly class PanelChecks
{
    public function __construct(
        private Container $container,
        private Declarations $declarations,
        private Catalogs $catalogs,
        private TransferProblems $transfers,
        private UserNotifications $notifications,
        private ActivityProblems $activity,
        private RelationManagers $managers,
        private Gate $gate,
    ) {}

    /**
     * @param  array<class-string, \Halogen\Resource<Model>>  $resources
     * @param  bool  $withSchema  Whether to read the migrated database too.
     * @param  string|null  $served  The key of the resource that the request serves, whose tables find a misspelt column.
     * @return Declarations What the check read.
     *
     * @throws InvalidDeclarations
     */
    public function run(PanelDefinition $panel, array $resources, bool $withSchema = false, ?string $served = null): Declarations
    {
        // A default may query a resource, which asks for the panel's resources, and those wait for this check.
        return Field::withholdingDefaults(fn (): Declarations => $this->read($panel, $resources, $withSchema, $served));
    }

    /** @param array<class-string, \Halogen\Resource<Model>> $resources */
    private function read(PanelDefinition $panel, array $resources, bool $withSchema, ?string $served): Declarations
    {
        $modules = new AssetModules($panel);
        // A request under debug checks the panel too, and its user may see fewer actions than the code places.
        $actions = new ResourceActions($this->container, ResourceAccess::open($this->gate));
        $checked = [...$resources, ...AccountResource::of($panel, $this->container)];
        $problems = [
            ...AccountProblems::of($panel),
            ...ProgramProblems::of($panel, $resources, $this->managers, $actions),
            ...AssistantProblems::of($panel, $resources, $actions),
            ...SettingProblems::of($panel),
            ...PaletteProblems::of($panel, $this->container),
            ...$this->catalogs->problems($panel),
            ...NavigationProblems::of($panel, $resources),
            ...AttributeProblems::of($resources),
            ...$this->container->make(AbilityList::class, ['panel' => $panel, 'resources' => $resources])->problems(),
            ...CollaborationProblems::of($panel, $resources),
            ...$modules->problems(),
            ...$panel->look->fileProblems(),
            ...(new PanelStylesheets($panel))->problems(),
            ...RenderHooks::problems($panel, $modules),
            ...$this->transfers->declared($panel, $resources),
            ...$this->activity->declared($panel, $resources),
            ...$this->container->make(TenancyProblems::class, ['panel' => $panel])->problems(),
            ...$this->container->make(TranslationProblems::class, ['panel' => $panel])->problems($resources),
            ...($withSchema ? [...$this->tables($panel, $resources), ...SearchExtension::problems($resources)] : []),
        ];
        $withSchema ? $this->declarations->checkWithSchema($checked, $panel, $problems) : $this->declarations->check($checked, $panel, $problems, $served);

        return $this->declarations;
    }

    /**
     * What the migrated database lacks besides the models' own tables.
     *
     * @param  array<class-string, \Halogen\Resource<Model>>  $resources
     * @return list<string>
     */
    public function tables(PanelDefinition $panel, array $resources): array
    {
        return [...CollaborationProblems::migrated($panel, $resources), ...ProgramProblems::migrated($panel), ...AssistantProblems::migrated($panel), ...$this->notifications->problems($panel), ...$this->transfers->migrated($panel, $resources), ...$this->activity->migrated($panel), ...ListViews::migrated($panel), ...DashboardLayouts::migrated($panel), ...UserTable::problems($panel)];
    }
}
