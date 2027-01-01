<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\CustomField;
use Halogen\Form\TextInput;
use Halogen\Schema\Icon;
use Illuminate\Validation\ValidationException;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

/**
 * Edits a media's name and the texts that the plugin declares. Its file keeps its name.
 *
 * @extends Action<Media, EditMediaInput>
 */
final class EditMedia extends Action
{
    public function __construct(private readonly MediaLibrary $plugin) {}

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        $texts = $this->plugin->texts();

        return $action->label(__('Edit'))->icon(Icon::Pencil)->modalSubmitActionLabel(__('Save changes'))
            ->schema(EditMediaInput::class, fn (Columns $input): array => [
                TextInput::make($input->name)->label(__('Name'))->required()->maxLength(255),
                ...($texts->isEmpty() ? [] : [
                    CustomField::make($input->texts, MediaLibrary::TEXTS)->label(__('Texts'))->hiddenLabel()->props([...$texts->props(), 'labels' => MediaTexts::labels()]),
                ]),
            ])
            ->fillUsing(fn (Media $media): EditMediaInput => new EditMediaInput($media->name, ['mimeType' => $media->mime_type, ...$texts->of($media->custom_properties, $media->mime_type)]));
    }

    public function handle(Media $media, EditMediaInput $input): ActionResult
    {
        $texts = $this->plugin->texts();
        $sent = SentTexts::from($input->texts);
        $name = trim($input->name);
        $problem = $texts->problem($media->custom_properties, $media->mime_type, $sent, $name);
        if ($problem !== null) {
            throw ValidationException::withMessages(['texts' => $problem]);
        }
        $media->name = $name;
        $media->custom_properties = $texts->into($media->custom_properties, $media->mime_type, $sent);
        $media->save();

        return ActionResult::success(__('The media is saved.'));
    }
}
