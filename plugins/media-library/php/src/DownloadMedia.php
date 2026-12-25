<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

/** @extends Action<Media, NoInput> */
final class DownloadMedia extends Action
{
    protected string $model = Media::class;

    public function ability(): string
    {
        return 'view';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Download'))->icon(Icon::Download)->downloads();
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        return ActionResult::download($record->toResponse(request()));
    }
}
