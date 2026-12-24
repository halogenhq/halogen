<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\Meetup;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\FileUpload;
use Halogen\Form\Hidden;
use Illuminate\Database\Eloquent\Model;

/**
 * Adds the speakers' decks to a meetup once it's over, beside those it holds, without opening its whole form. The event
 * page downloads each under the name that its speaker gave it.
 *
 * @extends Action<Meetup, UploadSlidesInput>
 */
final class UploadSlides extends Action
{
    protected string $model = Meetup::class;

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Upload slides'))
            ->pastLabel(__('Uploaded slides'))
            ->schema(UploadSlidesInput::class, fn (Columns $input): array => [
                FileUpload::make($input->slides)
                    ->disk('public')
                    ->directory('slides')
                    ->acceptedFileTypes('application/pdf')
                    ->maxSize(20_480)
                    ->required()
                    ->maxFiles(8)
                    ->storeFileNamesIn($input->slide_names),
                Hidden::make($input->slide_names),
            ]);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill([
            'slides' => [...$record->slides, ...$input->slides],
            'slide_names' => [...$record->slide_names, ...$input->slide_names],
        ])->save();

        return ActionResult::success(__('Slides uploaded.'));
    }
}
