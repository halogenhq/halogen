<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Action\ViewAction;
use Halogen\Attributes\Navigation;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TableColumn;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\HasNavigationBadge;
use Halogen\Resource;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationBadge;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/**
 * The tasks of the application's schedule, under the plugin's `scheduleMonitor()`.
 *
 * @extends \Halogen\Resource<ScheduledTask>
 */
#[Navigation(icon: Icon::CalendarClock, sort: 5)]
#[Slug('schedule')]
final class ScheduledTaskResource extends Resource implements HasNavigationBadge
{
    use PlacedByPlugin;

    protected string $model = ScheduledTask::class;

    protected ?string $recordStore = ScheduledTasks::class;

    public function modelLabel(): string
    {
        return __('scheduled task');
    }

    public function pluralModelLabel(): string
    {
        return __('scheduled tasks');
    }

    public function navigationLabel(): string
    {
        return __('Schedule');
    }

    public function navigationBadge(): ?NavigationBadge
    {
        $count = app(ScheduledTasks::class)->failing();

        return $count === 0 ? null : new NavigationBadge((string) $count, Color::Danger);
    }

    public function recordTitle(Columns $task): Column
    {
        return $task->name;
    }

    public function hasCreatePage(): bool
    {
        return false;
    }

    public function hasEditPage(): bool
    {
        return false;
    }

    public function form(Columns $task): Form
    {
        return Form::make([]);
    }

    public function table(Columns $task): Table
    {
        return Table::make([
            TextColumn::make($task->name)->label(__('Task'))->sortable(),
            TextColumn::enum($task->health)->label(__('Health'))->badge(),
            TextColumn::make($task->expression)->label(__('Runs')),
            TextColumn::make($task->last_finished_at)->label(__('Last finished'))->since()->placeholder(__('Never')),
            TextColumn::make($task->next_due_at)->label(__('Next due'))->dateTime()->placeholder(__('Run schedule-monitor:sync')),
        ])
            ->recordActions([ViewAction::make()])
            ->emptyStateHeading(__('No tasks'))
            ->emptyStateDescription(__('The schedule monitor follows none.'))
            ->emptyStateIcon(Icon::CalendarClock)
            ->paginated([25, 50, 100]);
    }

    public function infolist(Columns $task): Infolist
    {
        return Infolist::make([
            TextEntry::make($task->name)->label(__('Task')),
            TextEntry::enum($task->health)->label(__('Health'))->badge(),
            TextEntry::make($task->expression)->label(__('Runs')),
            TextEntry::make($task->next_due_at)->label(__('Next due'))->dateTime()->placeholder(__('Run schedule-monitor:sync')),
            RepeatableEntry::make($task->runs)
                ->label(__('Newest runs'))
                ->columnSpanFull()
                ->schema(ScheduledRun::class, fn (Columns $run): array => [
                    TextEntry::make($run->started_at)->dateTime(),
                    TextEntry::enum($run->outcome)->badge(),
                    TextEntry::make($run->took)->placeholder(__('Unknown')),
                    TextEntry::make($run->exit_code)->placeholder(__('None')),
                    TextEntry::make($run->error)->placeholder(__('None')),
                ])
                ->table([
                    TableColumn::make(__('Started')),
                    TableColumn::make(__('Outcome')),
                    TableColumn::make(__('Took')),
                    TableColumn::make(__('Exit code')),
                    TableColumn::make(__('Error')),
                ]),
        ]);
    }
}
