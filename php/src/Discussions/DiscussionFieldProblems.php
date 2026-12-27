<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Halogen\Eloquent\Column;
use Halogen\Entries\Entry;
use Halogen\Entries\FileEntry;
use Halogen\Entries\ImageEntry;
use Halogen\Files\HoldsFiles;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Form\Hidden;
use Halogen\Form\ListField;
use Halogen\Form\MarkdownEditor;
use Halogen\Form\RichEditor;
use Halogen\PanelDefinition;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Illuminate\Database\Eloquent\Model;
use ReflectionMethod;

/**
 * What keeps the assistant from a record's discussion, or would show a reader what they may not see.
 *
 * @internal
 */
final class DiscussionFieldProblems
{
    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<string>
     */
    public static function of(PanelDefinition $panel, Resource $resource): array
    {
        $access = $resource->resolveAi();
        if ($access->discussionFields === null) {
            return [];
        }
        $problems = array_keys(array_filter([
            'lets people ask the assistant in a discussion that no record has: return true from hasDiscussions(), or drop discussionFields().' => ! $resource->hasDiscussions(),
            "lets people ask an assistant that the panel lacks: add assistant() to the [{$panel->id}] panel, or drop discussionFields()." => $panel->assistant === null,
        ]));
        foreach ($access->discussionFields as $column) {
            $problem = self::ofColumn($resource, $column, $access->withheld);
            if ($problem !== null) {
                $problems[] = $problem;
            }
        }

        return $problems;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $withheld
     */
    private static function ofColumn(Resource $resource, mixed $column, array $withheld): ?string
    {
        if (! $column instanceof Column || $column->isInput || $column->model() !== $resource->model()) {
            $name = is_object($column) && method_exists($column, 'name') ? $column->name() : null;

            return 'names'.(is_string($name) ? " [{$name}]" : ' what is no column').' in discussionFields(), which takes the columns of the record itself.';
        }
        /** @var Column<Model, mixed> $column */
        $at = "names [{$column->name()}] in discussionFields()";
        if (in_array($column->name(), $withheld, true)) {
            return "{$at} and in withoutFields(): keep one of the two.";
        }
        if (array_any(DiscussionFields::shownBy($resource, $column), self::isNoText(...))) {
            return "{$at}, which takes no file, no password and no related record.";
        }
        $model = $column->holder();
        if (in_array($column->name(), $model->getHidden(), true) || $model->getVisible() !== [] && ! in_array($column->name(), $model->getVisible(), true)) {
            return "{$at}, and the model hides it from its JSON, so no page shows it.";
        }
        foreach (self::pages($resource) as $page => $components) {
            $shown = DiscussionFields::among($components, $column);
            if (self::isTitle($resource, $column) || array_any($shown, fn (Field|Entry $component): bool => ! self::isConditional($component))) {
                continue;
            }

            return $shown === []
                ? "{$at}, and {$page} doesn't show it to those who read the discussion there."
                : "{$at}, and a rule hides it from some of those who read the discussion: drop the rule, or the name.";
        }

        return null;
    }

    /**
     * What each page that opens a discussion shows.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return array<string, list<Field|Entry>>
     */
    private static function pages(Resource $resource): array
    {
        $form = $resource->resolveForm();
        $on = fn (Operation $operation): array => array_values(array_filter(
            [...$form->fields, ...$form->entries()],
            fn (Field|Entry $component): bool => ! $component instanceof Hidden && ($component instanceof Field ? $component->showsOn($operation) : ! in_array($operation, $component->shown->hiddenOn, true)),
        ));
        $viewed = array_filter($resource->resolveInfolist()->entries ?? [], fn (Entry $entry): bool => ! in_array(Operation::View, $entry->shown->hiddenOn, true));

        return [
            ...($resource->hasViewPage() ? ['the View page' => $resource->resolveInfolist() === null ? $on(Operation::View) : array_values($viewed)] : []),
            ...($resource->hasEditPage() && ! $resource->isSimple() ? ['the form' => $on(Operation::Edit)] : []),
        ];
    }

    /**
     * Whether every page of the record has the column in its heading.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Column<Model, mixed>  $column
     */
    private static function isTitle(Resource $resource, Column $column): bool
    {
        return $resource->resolveRecordTitle()?->name() === $column->name()
            && (new ReflectionMethod($resource, 'recordTitleUsing'))->getDeclaringClass()->getName() === Resource::class;
    }

    private static function isConditional(Field|Entry $component): bool
    {
        return $component instanceof Field ? $component->isConditional() : $component->shown->isConditional();
    }

    private static function isNoText(Field|Entry $component): bool
    {
        // An editor holds files too, beside its text.
        $isFile = $component instanceof HoldsFiles && ! $component instanceof RichEditor && ! $component instanceof MarkdownEditor || $component instanceof FileEntry || $component instanceof ImageEntry;

        return $isFile || $component instanceof ListField || $component instanceof ChoosesRecords && $component->relatedRecords() !== null || $component instanceof Field && $component->isWriteOnly();
    }
}
