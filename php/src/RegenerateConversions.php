<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\Input;
use Halogen\Action\NoInput;
use Halogen\Schema\Icon;
use Illuminate\Cache\RateLimiting\Limit;
use Illuminate\Database\Eloquent\Model;
use Spatie\MediaLibrary\Conversions\FileManipulator;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

/** @extends Action<Media, NoInput> */
final class RegenerateConversions extends Action
{
    protected string $model = Media::class;

    public function __construct(private readonly FileManipulator $files) {}

    public function ability(): string
    {
        return 'update';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label(__('Regenerate conversions'))->icon(Icon::RefreshCw)
            ->requiresConfirmation()
            ->modalDescription(__('A worker of the media queue generates the media\'s conversions again.'))
            // The same definitions give the same conversions, so three an hour leave room to try a failed one again.
            ->rateLimit(Limit::perHour(3));
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $this->files->createDerivedFiles($record, queueAll: true);

        return ActionResult::success(__('The conversions are on their way.'));
    }
}
