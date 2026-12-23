<?php

declare(strict_types=1);

namespace Halogen\Tags;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\KeyValue;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Validation\ValidationException;
use Spatie\Tags\Tag;

/** @extends Action<Tag, RenameTagInput> */
final class RenameTag extends Action
{
    protected string $model = Tag::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Rename'))->icon(Icon::Languages)
            ->schema(RenameTagInput::class, fn (Columns $input): array => [
                KeyValue::make($input->names)->label(__('Names'))->keyLabel(__('Language'))->valueLabel(__('Name'))
                    ->keyPlaceholder(__('vi'))->withoutDeleting()->withoutEditingKeys(),
            ])
            ->fillUsing(fn (Tag $tag): RenameTagInput => new RenameTagInput($tag->getTranslations('name') + [$tag::getLocale() => '']))
            ->modalHeading(__('Rename the tag'))
            ->modalDescription(__('Name it in each language that its readers use. A blank name keeps the one it has.'))
            ->modalSubmitActionLabel(__('Rename'));
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $held = $record->getTranslations('name');
        $refused = [];
        foreach ($input->names as $locale => $name) {
            $locale = (string) $locale;
            $name = trim($name);
            if ($name === '' || $name === ($held[$locale] ?? null)) {
                continue;
            }
            if (preg_match('/^[A-Za-z0-9_-]+$/D', $locale) !== 1) {
                $refused[] = __('`:language` isn\'t a language tag, such as `en` or `pt-BR`.', ['language' => $locale]);
            } elseif ($record::findManyFromString([$name], $record->getAttribute('type'), $locale)->except([$record->getKey()])->isNotEmpty()) {
                $refused[] = __('Another tag of this type is named :name in `:language`.', ['name' => $name, 'language' => $locale]);
            } else {
                $record->setTranslation('name', $locale, $name);
            }
        }
        if ($refused !== []) {
            throw ValidationException::withMessages(['names' => $refused]);
        }
        $record->save();

        return ActionResult::success(__('Tag renamed.'));
    }
}
