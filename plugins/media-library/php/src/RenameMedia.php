<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Schema\Icon;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

/**
 * Renames a media, whose file keeps its name.
 *
 * @extends Action<Media, RenameInput>
 */
final class RenameMedia extends Action
{
    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Rename'))->icon(Icon::Pencil)
            ->schema(RenameInput::class, fn (Columns $input): array => [TextInput::make($input->name)->label(__('Name'))->required()->maxLength(255)])
            ->fillUsing(fn (Media $media): RenameInput => new RenameInput($media->name));
    }

    public function handle(Media $media, RenameInput $input): ActionResult
    {
        $media->name = trim($input->name);
        $media->save();

        return ActionResult::success(__('The media is renamed.'));
    }
}
