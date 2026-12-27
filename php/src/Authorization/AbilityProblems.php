<?php

declare(strict_types=1);

namespace Halogen\Authorization;

use Halogen\DeclarationCheck;
use Halogen\Form\Field;
use Halogen\Form\TagsInput;
use Halogen\Http\NoRecord;
use Halogen\Http\PageResource;
use Halogen\Http\SourceResource;
use Halogen\Resource;
use Halogen\Stores\DeletesRecords;
use Illuminate\Database\Eloquent\Model;
use ReflectionMethod;

/**
 * The abilities that the parts of a panel ask for, against the policies and the gates.
 *
 * @internal
 */
final readonly class AbilityProblems
{
    public function __construct(private DeclarationCheck $check) {}

    /** @param \Halogen\Resource<Model> $resource */
    public function policy(Resource $resource): void
    {
        $policy = $this->check->gate->getPolicyFor($resource->model());
        if (! is_object($policy)) {
            $this->check->problems[] = DeclarationCheck::at($resource).": {$resource->model()} has no policy, so the panel lets nobody reach it.";

            return;
        }
        // Laravel denies what a policy leaves out, without asking its `before()`.
        $store = $resource->recordStore();
        $asked = [
            'viewAny',
            ...($resource->hasCreatePage() ? ['create'] : []),
            // A policy without `view` lets the users view what they may update.
            ...($resource->hasEditPage() || ! is_callable([$policy, 'view']) ? ['update'] : []),
            ...($store === null || $store instanceof DeletesRecords ? ['delete'] : []),
        ];
        $missing = array_filter($asked, fn (string $ability): bool => ! is_callable([$policy, $ability]));
        if ($missing !== []) {
            $this->check->problems[] = DeclarationCheck::at($resource).': '.$policy::class.' lacks '.implode(', ', array_map(fn (string $ability): string => "{$ability}()", $missing)).'.';
        }
    }

    /** @param class-string<Model>|null $model */
    public function ability(string $at, ?string $model, string $ability, bool $takesRecord): void
    {
        $policy = $model === null ? null : $this->check->gate->getPolicyFor($model);
        if (is_object($policy) && is_callable([$policy, $ability])) {
            if (! $takesRecord && method_exists($policy, $ability) && (new ReflectionMethod($policy, $ability))->getNumberOfRequiredParameters() > 1) {
                $this->check->problems[] = "{$at} runs on no record, and ".$policy::class."::{$ability}() takes one.";
            }
        } elseif (! $this->check->gate->has($ability)) {
            $this->check->problems[] = "{$at} asks for the ability [{$ability}], which ".match (true) {
                is_object($policy) => $policy::class.' lacks.',
                $model === null => 'no gate has. Name the model whose policy to ask.',
                $model === NoRecord::class => 'no gate has.',
                default => "no policy of {$model} and no gate has.",
            };
        }
    }

    public function newTags(string $at, Field $field): void
    {
        if ($field instanceof TagsInput && $field->newTagsAbility !== null) {
            $this->ability($at, $field->newTagsModel(), $field->newTagsAbility, takesRecord: false);
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function itemAbility(string $at, Resource $resource, string $ability): void
    {
        $model = self::gated($resource);
        if ($resource instanceof SourceResource) {
            $this->ability($at, $model, $ability, takesRecord: false);

            return;
        }
        $policy = $this->check->gate->getPolicyFor($model);
        if (! is_object($policy)) {
            $this->check->problems[] = "{$at} asks for the ability [{$ability}], and {$model} has no policy.";
        } elseif (! is_callable([$policy, $ability])) {
            $this->check->problems[] = "{$at} asks for the ability [{$ability}], which ".$policy::class.' lacks.';
        }
    }

    /**
     * The model whose policy holds the abilities that the resource's parts ask for.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return class-string<Model>
     */
    public static function gated(Resource $resource): string
    {
        $resource = $resource instanceof SourceResource ? $resource->page : $resource;

        return $resource instanceof PageResource ? $resource->abilityModel() ?? NoRecord::class : $resource->model();
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $abilities
     */
    public function shownFor(string $at, Resource $resource, array $abilities, bool $isModal): void
    {
        foreach (array_unique($abilities) as $ability) {
            $isModal ? $this->ability($at, self::gated($resource), $ability, takesRecord: false) : $this->itemAbility($at, $resource, $ability);
        }
    }
}
