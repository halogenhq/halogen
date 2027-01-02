<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Halogen\Action\BoundAction;
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Form\MorphKey;
use Halogen\Http\ActionSchema;
use Halogen\Http\ListTables;
use Halogen\Http\ResourceAccess;
use Halogen\PanelResources;
use Halogen\Records\Exposed;
use Halogen\Records\JsonSchemas;
use Halogen\Records\ProgramRecords;
use Halogen\Records\ProgramRelations;
use Halogen\Relations\RegisteredManager;
use Halogen\Schema\Operation;
use Halogen\Table\Column;
use Halogen\Table\Group;
use Halogen\Table\Lens;
use Halogen\Table\Tab;
use Illuminate\Database\Eloquent\Model;

/**
 * Describes to a client what its user reaches: the resources with their fields, lists, actions and relations.
 *
 * @internal
 */
final readonly class Descriptions
{
    public function __construct(
        private Reach $reach,
        private PanelResources $resources,
        private ListTables $tables,
        private ResourceAccess $access,
        private FieldSchemas $schemas,
        private ActionSchema $actions,
        private ProgramRelations $relations,
    ) {}

    public function answer(Arguments $asked): ToolReply
    {
        $slug = $asked->text('resource');
        $described = $slug === null
            ? array_filter($this->reach->resources(), fn (Exposed $at): bool => $this->reach->describes($at->resource))
            : [$this->reach->described($slug)];
        $panel = [];
        foreach ($this->reach->panelActions() as $name => [$page, $action]) {
            $panel[] = [
                'name' => $name,
                'label' => $this->actions->one($page, $action)->label,
                'destructive' => Reach::destroys($action),
                'confirms' => $this->reach->confirms($page, $action),
                'input' => $this->schemas->action($page, $action),
            ];
        }

        return ToolReply::of('the description of the resources that you reach', ['resources' => array_values(array_map($this->resource(...), $described)), 'panelActions' => $panel]);
    }

    /** @return array<string, mixed> */
    private function resource(Exposed $at): array
    {
        $resource = $at->resource;
        $title = $resource->resolveRecordTitle()?->name();
        $tools = $this->reach->tools($at);
        $create = in_array(Tool::CreateRecord, $tools, true) ? $this->schemas->input($at, Operation::Create) : null;
        $needs = in_array(Tool::CreateRecord, $tools, true) && $create === null ? ProgramRecords::requiredOfPages($at, Operation::Create) : [];
        $offered = array_filter($tools, fn (Tool $tool): bool => $tool !== Tool::CreateRecord || $needs === []);
        $parent = $resource->parentResource();

        return [
            'resource' => $resource->slug(),
            'label' => $resource->navigationLabel(),
            'recordLabel' => $resource->modelLabel(),
            'description' => $at->access->description,
            'key' => (new ($resource->model()))->getRouteKeyName(),
            'titleAttribute' => in_array($title, $at->access->withheld, true) ? null : $title,
            'parent' => $parent === null ? null : ['resource' => $parent->slug(), 'required' => true],
            'fields' => $this->fields($at),
            'tabs' => array_map(fn (Tab $tab): array => ['name' => $tab->name, 'label' => $tab->toSchema()->label], $this->tables->of($at->resource)->tabs),
            'lenses' => $this->lenses($at),
            ...$this->list($at),
            'create' => $needs === [] ? $create : ['unavailable' => 'A record can\'t be created here: it requires '.implode(', ', $needs).', which only the panel\'s pages fill.'],
            'update' => in_array(Tool::UpdateRecord, $tools, true) ? $this->schemas->input($at, Operation::Edit) : null,
            'actions' => array_values(array_map(fn (BoundAction $action): array => $this->action($at, $action), $this->reach->actions($at))),
            'relationships' => array_map(fn (RegisteredManager $manager): array => $this->relation($at, $manager), $this->reach->relations($at)),
            'tools' => array_map(fn (Tool $tool): string => $tool->value, array_values($offered)),
        ];
    }

    /** @return list<array<string, mixed>> */
    private function fields(Exposed $at): array
    {
        $fields = [];
        foreach ($this->schemas->fields($at) as $name => [$field, $schema]) {
            $types = [];
            foreach ($field instanceof MorphKey ? $field->types : [] as $type => $offered) {
                $related = $this->resources->ofModel($offered->model);
                if ($related !== null && $this->reach->describes($related)) {
                    $types[$type] = $related->slug();
                }
            }
            $fields[] = [
                'name' => $name,
                'label' => $schema['title'] ?? $field->resolvedLabel(),
                'schema' => $schema,
                'relatedResource' => $this->relatedBy($field),
                ...($field instanceof MorphKey ? ['relatedResources' => (object) $types] : []),
            ];
        }

        return $fields;
    }

    private function relatedBy(Field $field): ?string
    {
        $offered = $field instanceof ChoosesRecords ? $field->relatedRecords() : null;

        return $offered === null ? null : $this->slugOf($offered->model);
    }

    /** @param class-string<Model> $model */
    private function slugOf(string $model): ?string
    {
        $related = $this->resources->ofModel($model);

        return $related !== null && $this->reach->describes($related) ? $related->slug() : null;
    }

    /** @return list<array<string, mixed>> Each with what its own list offers a client's query. */
    private function lenses(Exposed $at): array
    {
        return array_map(
            fn (Lens $lens): array => ['name' => $lens->name, 'label' => $lens->shownLabel(), ...$this->list(new Exposed($at->resource->through($lens), $at->access, $at->program))],
            $this->access->lenses($at->resource),
        );
    }

    /** @return array<string, mixed> What a list offers a client's query. */
    private function list(Exposed $at): array
    {
        $table = $this->tables->of($at->resource);
        $sorts = array_filter($table->columns, fn (Column $column): bool => $column->isSortable && $at->tellsColumn($column));

        return [
            // A screen names a column by them: a program can't tell from the fields whether a list shows an author as
            // `user_id` or as `user__name`.
            'columns' => array_values(array_map(fn (Column $column): array => ['name' => $column->name(), 'label' => $column->shownLabel()], array_filter($table->columns, $at->tellsColumn(...)))),
            'filters' => $this->schemas->filters($table, $this->slugOf(...)),
            'sorts' => array_values(array_map(fn (Column $column): string => $column->name(), $sorts)),
            'groups' => array_map(fn (Group $group): array => ['name' => $group->name(), 'label' => $group->toSchema()->label], $table->groups),
            'search' => [
                'searchable' => $table->searched !== [],
                'columns' => array_map(fn (ModelColumn|RelatedColumn|Aggregate $column): string => $column->name(), $table->searched),
            ],
        ];
    }

    /** @return array<string, mixed> */
    private function action(Exposed $at, BoundAction $action): array
    {
        $shown = $this->actions->one($at->resource, $action);
        $tool = $at->access instanceof AiAccess ? $at->access->toolOf($action) : null;

        return [
            'name' => $action->name,
            'label' => $shown->label,
            'description' => $tool?->description,
            'runsOn' => Reach::runsOn($action),
            'destructive' => Reach::destroys($action),
            'confirms' => $this->reach->confirms($at->resource, $action),
            'queued' => $shown->queued === true,
            'requiresVersion' => $action->isVersioned() && $at->isVersioned(),
            'input' => $tool?->input === null ? $this->schemas->action($at->resource, $action) : JsonSchemas::ofInput($at->access::inputOf($tool->input)),
        ];
    }

    /** @return array<string, mixed> */
    private function relation(Exposed $at, RegisteredManager $manager): array
    {
        $managed = $this->relations->unbound($at, $manager);
        $row = $manager->manager->joinRowForm();

        return [
            'name' => $manager->name,
            'label' => $manager->tab()->label,
            'relatedResource' => $this->slugOf($manager->related()),
            'actions' => array_keys($this->relations->actions($managed)),
            'input' => $row === null ? null : $this->schemas->joinRow($this->relations->rowFields($managed, $row)),
        ];
    }
}
