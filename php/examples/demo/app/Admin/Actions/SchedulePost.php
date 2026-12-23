<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Enums\Stage;
use App\Models\Post;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\FooterAction;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\RelativeDate;
use Halogen\Schema\Icon;
use Illuminate\Database\Eloquent\Model;

/** @extends Action<Post, SchedulePostInput> */
final class SchedulePost extends Action implements FooterAction
{
    protected string $model = Post::class;

    public function ability(): string
    {
        return 'publish';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Schedule instead'))
            ->pastLabel(__('Scheduled'))
            ->schema(SchedulePostInput::class, fn (Columns $input): array => [
                DateTimePicker::make($input->publish_on)
                    ->required()
                    ->afterDate(RelativeDate::Now)
                    ->helperText(__('The post waits in the editorial calendar until then.')),
            ])
            ->modalHeading(__('Schedule the post'))
            ->modalSubmitActionLabel(__('Schedule post'))
            ->modalIcon(Icon::CalendarClock);
    }

    public function fillFrom(Model $record, Input $parent): SchedulePostInput
    {
        return new SchedulePostInput($parent instanceof PublishInput ? $parent->published_at : null);
    }

    public function handle(Model $record, Input $input): ActionResult
    {
        $record->forceFill(['stage' => Stage::Ready, 'published_at' => $input->publish_on, 'lock_version' => $record->lock_version + 1])->save();

        return ActionResult::success(__('Scheduled.'));
    }
}
