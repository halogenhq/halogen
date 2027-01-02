<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Authorization\AbilityNames;
use Halogen\Form\Field;
use Halogen\Form\ListField;
use Halogen\Form\RelatedRecord;
use Halogen\Form\Repeater;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Str;

/**
 * The policy method behind each ability, in snake case as the contract names abilities.
 *
 * @internal
 */
final readonly class PolicyMethods
{
    public function __construct(private AbilityNames $names) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<array{ability: string, method: string}>
     */
    public function ofResource(Resource $resource): array
    {
        $methods = [];
        // Each with the one that decides for a policy without it.
        $asked = [
            'viewAny' => null, 'create' => null, 'view' => 'update', 'update' => null, 'delete' => null,
            ...($resource->hasTrash() ? ['restore' => null, 'forceDelete' => null] : []),
            ...($resource->resolveExporter() === null ? [] : ['export' => 'viewAny']),
            ...($resource->resolveImporter() === null ? [] : ['import' => 'create']),
        ];
        foreach ($asked as $ability => $instead) {
            $method = $this->method($resource->model(), $ability) ?? ($instead === null ? null : $this->method($resource->model(), $instead));
            if ($method !== null) {
                $methods[] = ['ability' => Str::snake($ability), 'method' => $method];
            }
        }

        return $methods;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<array{component: string, name: string, decides: string, method: string}>
     */
    public function ofComponents(Resource $resource, RelatedItems $items): array
    {
        $model = $resource->model();
        $methods = $this->ofFields($resource->resolveForm()->fields, $model, $items);
        $table = $resource->resolveTable();
        foreach ($table->columns as $column) {
            $methods[] = $this->item('column', $column->name(), 'visible', $model, array_filter([$column->ability]));
        }
        foreach ($table->filters as $filter) {
            $methods[] = $this->item('filter', $filter->name, 'visible', $model, array_filter([$filter->ability]));
        }
        foreach ($table->tabs as $tab) {
            $methods[] = $this->item('tab', $tab->name, 'visible', $model, array_filter([$tab->ability]));
        }
        foreach ($resource->resolveLenses() as $lens) {
            $methods[] = $this->item('lens', $lens->name, 'visible', $model, array_filter([$lens->ability]));
        }
        foreach ([...$resource->resolveForm()->entries(), ...$resource->resolveInfolist()->entries ?? []] as $entry) {
            $methods[] = $this->item('entry', $entry->name(), 'visible', $model, $entry->shown->abilities);
        }

        return array_values(array_unique(array_merge(...$methods), SORT_REGULAR));
    }

    /**
     * An item's field is named under its list, as in `tiers.price`.
     *
     * @param  list<Field>  $fields
     * @param  class-string<Model>  $model  Whose policy decides.
     * @return list<list<array{component: string, name: string, decides: string, method: string}>>
     */
    private function ofFields(array $fields, string $model, RelatedItems $items, string $under = ''): array
    {
        $methods = [];
        foreach ($fields as $field) {
            $name = $under.$field->name();
            $methods[] = $this->item('field', $name, 'visible', $model, $field->abilitiesToSee());
            $methods[] = $this->item('field', $name, 'editable', $model, array_filter([$field->editableAbility]));
            if (! $field instanceof ListField) {
                continue;
            }
            // The related records have a policy of their own, and the row of a join table has none.
            $holder = match (true) {
                $field instanceof RelatedRecord && $field->manager === null,
                $field instanceof Repeater && ! $field->isJson() && ! $field->isJoinTable => $items->resourceOf($field)->model(),
                default => $model,
            };
            foreach ($field->itemForms() as $form) {
                $methods = [...$methods, ...$this->ofFields($form->form->fields, $holder, $items, $form->schemaPath($name))];
            }
        }

        return $methods;
    }

    /**
     * @param  class-string<Model>  $model
     * @param  array<string>  $abilities
     * @return list<array{component: string, name: string, decides: string, method: string}>
     */
    private function item(string $component, string $name, string $decides, string $model, array $abilities): array
    {
        // A gate's own ability has no policy, so its name stands alone.
        return array_map(fn (string $ability): array => ['component' => $component, 'name' => $name, 'decides' => $decides, 'method' => $this->method($model, $ability) ?? $ability], array_values($abilities));
    }

    /** @param class-string<Model> $model */
    private function method(string $model, string $ability): ?string
    {
        return $this->names->isInPolicy($ability, $model) ? $this->names->of($ability, $model)?->name : null;
    }
}
