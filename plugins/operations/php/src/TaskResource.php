<?php

declare(strict_types=1);

namespace Halogen\Operations;

use Halogen\Action\Definition;
use Halogen\Action\Item;
use Halogen\Attributes\Navigation;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TableColumn;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/**
 * The tasks that the staff starts, under the plugin's `tasks()`.
 *
 * @extends \Halogen\Resource<Task>
 */
#[Navigation(icon: Icon::CirclePlay, sort: 6)]
#[Slug('operations-tasks')]
final class TaskResource extends Resource
{
    use PlacedByPlugin;

    protected string $model = Task::class;

    protected ?string $recordStore = Tasks::class;

    public function modelLabel(): string
    {
        return __('task');
    }

    public function pluralModelLabel(): string
    {
        return __('tasks');
    }

    public function navigationLabel(): string
    {
        return __('Tasks');
    }

    public function recordTitle(Columns $task): Column
    {
        return $task->label;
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
            TextColumn::make($task->label)->label(__('Task'))->description($task->description),
            TextColumn::make($task->last_run_at)->label(__('Last run'))->since()->dateTooltip()->placeholder(__('Never')),
            TextColumn::enum($task->outcome)->label(__('Outcome'))->badge(),
            TextColumn::make($task->started_by)->label(__('Started by')),
        ])
            ->recordActions($this->actions())
            ->poll(10)
            ->emptyStateHeading(__('No tasks'))
            ->emptyStateIcon(Icon::CirclePlay)
            ->paginated([25, 50, 100]);
    }

    public function infolist(Columns $task): Infolist
    {
        return Infolist::make([
            TextEntry::make($task->description)->label(__('Description'))->columnSpanFull()->placeholder(__('None')),
            RepeatableEntry::make($task->runs)
                ->label(__('Newest runs'))
                ->columnSpanFull()
                ->schema(TaskRun::class, fn (Columns $run): array => [
                    TextEntry::make($run->started_at)->dateTime(),
                    TextEntry::enum($run->outcome)->badge(),
                    TextEntry::make($run->took)->placeholder(__('Unknown')),
                    TextEntry::make($run->started_by)->placeholder(__('Unknown')),
                ])
                ->table([
                    TableColumn::make(__('Started')),
                    TableColumn::make(__('Outcome')),
                    TableColumn::make(__('Took')),
                    TableColumn::make(__('Started by')),
                ]),
        ]);
    }

    public function viewHeaderActions(Columns $task): array
    {
        return $this->actions();
    }

    /** @return list<Item> Each on its own row, whatever its definition's `visibleUsing()` says. */
    private function actions(): array
    {
        return array_map(function (string $action): Item {
            $name = Task::of($action)->name;

            return $action::using(fn (Definition $definition): Definition => $definition->name($name)->visibleUsing(fn (Task $task): bool => $task->name === $name));
        }, $this->plugin->allTasks());
    }
}
