<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Files\FileStorage;
use Halogen\Http\AssetModules;
use Halogen\Http\ResourceActions;
use Halogen\Relations\RelationManagers;
use Halogen\Transfers\TransferProblems;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Database\Eloquent\Model;

final class Declarations
{
    /** @var list<array{string, string, bool, array<string, mixed>}> Of the last check: see DeclarationCheck. */
    private array $components = [];

    public function __construct(private readonly Gate $gate, private readonly ResourceActions $actions, private readonly RelationManagers $managers, private readonly TransferProblems $transfers) {}

    /**
     * What the models declare in PHP, with no query.
     *
     * @param  iterable<Resource<*>>  $resources
     * @param  PanelDefinition|null  $panel  The panel that holds them, or null to check them alone, without its settings.
     * @param  list<string>  $problems  Those of the panel's own settings.
     * @param  string|null  $served  The key of the resource that the request serves, whose misspelt columns its tables tell.
     *
     * @throws InvalidDeclarations
     */
    public function check(iterable $resources, ?PanelDefinition $panel = null, array $problems = [], ?string $served = null): void
    {
        $this->run([...$resources], $panel, $problems, readsTables: false, served: $served);
    }

    /**
     * The columns of the migrated database too.
     *
     * @param  iterable<Resource<*>>  $resources
     * @param  PanelDefinition|null  $panel  The panel that holds them, or null to check them alone, without its settings.
     * @param  list<string>  $problems  Those of the panel's own settings.
     *
     * @throws InvalidDeclarations
     */
    public function checkWithSchema(iterable $resources, ?PanelDefinition $panel = null, array $problems = []): void
    {
        $this->run([...$resources], $panel, $problems, readsTables: true);
    }

    /**
     * What `props()` gives the components of the resources that the last check read.
     *
     * @internal
     *
     * @return list<array{at: string, component: string, props: array<string, mixed>}>
     */
    public function shownProps(): array
    {
        return array_map(fn (array $drawn): array => ['at' => $drawn[0], 'component' => $drawn[1], 'props' => $drawn[3]], array_values(array_filter($this->components, fn (array $drawn): bool => ! $drawn[2])));
    }

    /**
     * @param  array<Resource<*>>  $resources
     * @param  list<string>  $problems
     */
    private function run(array $resources, ?PanelDefinition $panel, array $problems, bool $readsTables, ?string $served = null): void
    {
        /** @var array<\Halogen\Resource<Model>> $resources */
        $check = new DeclarationCheck($this->gate, $this->actions, $this->managers, $this->transfers, $resources, $panel, $problems, $readsTables);
        foreach ($check->declared as $class => $resource) {
            // The records of a store have no table whose columns to check.
            $check->readsTables = $readsTables && $resource->recordStore() === null;
            $check->served = $class === $served && $resource->recordStore() === null ? $resource : null;
            self::resource($check, $resource);
        }
        $check->readsTables = $readsTables;
        foreach ($check->lenses as $name => $lens) {
            $check->served = $name === $served && $lens->recordStore() === null ? $lens : null;
            $check->resources->lens($lens);
        }
        $check->served = null;
        array_map($check->pages->page(...), $check->declaredPages);
        array_map($check->pages->accountPage(...), $check->accounts);
        if ($panel !== null) {
            self::filesDisk($check, $panel);
            self::policyDisks($check, $panel);
        }
        if ($panel?->renderer !== null) {
            self::unlistedComponents($check, new AssetModules($panel));
        }
        $check->actions->queue($panel === null || $panel->notifications->isStored);
        $this->components = $check->components;
        if ($check->problems !== []) {
            throw new InvalidDeclarations(array_values(array_unique($check->problems)), $check->missing);
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private static function resource(DeclarationCheck $check, Resource $resource): void
    {
        if (! $check->resources->hasKey($resource)) {
            return;
        }
        $check->abilities->policy($resource);
        $check->resources->tenant($resource);
        $check->resources->nesting($resource);
        $check->resources->version($resource);
        array_push($check->problems, ...HookNames::problems($resource));
        if (($resource->autosave() ?? 1) < 1) {
            $check->problems[] = $resource::class.'::autosave() needs a second at least.';
        }
        if ($check->fields->each($resource, 'form', fn (): array => $resource->resolveForm()->fields)) {
            $check->forms->form($resource::class.'::form()', $resource, $resource->resolveForm(), isPage: true);
        }
        $check->entries->infolist($resource);
        $check->fields->each($resource, 'table', fn (): array => [...($table = $resource->resolveTable())->columns, ...$table->filters]);
        $check->tables->list($resource);
        $check->resources->subNavigation($resource);
        $check->actions->actions($resource);
        $check->resources->transfers($resource);
        $check->managers->managers($resource);
        $check->widgets->widgetsOf($resource);
    }

    private static function filesDisk(DeclarationCheck $check, PanelDefinition $panel): void
    {
        $storage = (new FileStorage)->onDisk($panel->filesDisk);
        if (! $check->hasUploads && ! $check->keepsActionFiles) {
            return;
        }
        [$where, $what] = $check->hasUploads ? ['where an upload waits for its save', 'uploads wait'] : ['which keeps the files that actions answer with', "actions' files are"];
        if ($storage->problem() !== null) {
            $check->problems[] = "The panel's filesDisk() [{$panel->filesDisk}], {$where}, {$storage->problem()}";
        } elseif ($storage->isPublic() && ! $panel->security->allowsPublicFilesDisk) {
            $check->problems[] = "The panel's {$what} on [{$panel->filesDisk}], a public disk, where anyone reads them. Name a private one with `filesDisk()`.";
        }
    }

    private static function policyDisks(DeclarationCheck $check, PanelDefinition $panel): void
    {
        foreach ($panel->security->contentSecurityPolicy->disks as $disk) {
            if (config("filesystems.disks.{$disk}") === null) {
                $check->problems[] = "The panel's contentSecurityPolicyDisk() [{$disk}] names a disk that config/filesystems.php lacks. Add the disk there, or name one it has.";
            }
        }
    }

    /** What a page would show as a placeholder, since no module registers its component. */
    private static function unlistedComponents(DeclarationCheck $check, AssetModules $modules): void
    {
        foreach (array_unique(array_map(fn (array $drawn): array => array_slice($drawn, 0, 3), $check->components), SORT_REGULAR) as [$at, $component, $isPage]) {
            if (! $modules->lists($component, $isPage)) {
                $check->problems[] = "{$at} shows the component [{$component}], which no module of assetModules() lists: register it in one, and name it in the module's ".($isPage ? 'pages()' : 'components()').'.';
            }
        }
    }
}
