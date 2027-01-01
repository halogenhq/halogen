<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Diary;

use Halogen\Action\Page;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\PageHeading;
use Halogen\Table\Calendar;
use Halogen\Table\Planner;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;
use Halogen\Table\TextInputColumn;
use Halogen\Tests\Fixtures\Workshop\Repair;
use Illuminate\Database\Eloquent\Model;

/** @extends \Halogen\Resource<Repair> */
final class RepairResource extends Resource
{
    protected string $model = Repair::class;

    public function recordTitle(Columns $repair): Column
    {
        return $repair->title;
    }

    public function hasVersionCheck(): bool
    {
        return false;
    }

    public function pageHeading(Page $page): PageHeading
    {
        return $page === Page::Create ? new PageHeading(title: 'Book a repair', breadcrumb: 'Book') : new PageHeading(subheading: 'Repairs start at nine.');
    }

    public function recordHeading(Page $page, Model $repair): ?PageHeading
    {
        return $page === Page::Edit && $repair->paid ? new PageHeading(heading: "{$repair->title}, paid", subheading: 'The customer has the receipt.') : null;
    }

    public function form(Columns $repair): Form
    {
        return Form::make([
            TextInput::make($repair->title)->required()->maxLength(20),
            TextInput::make($repair->minutes)->integer(),
        ]);
    }

    public function table(Columns $repair): Table
    {
        return Table::make([
            TextInputColumn::make($repair->title),
            TextColumn::make($repair->due_at)->visibleFor('seeCode'),
        ])->filters([TernaryFilter::make($repair->paid)])->recordActions([Finish::class])->toolbarActions([FinishSelected::class])
            ->calendar(Calendar::make($repair->due_at)->withoutMoves())
            ->planner(Planner::make($repair->due_at)->relationship($repair->mechanic->name)->nullable()->withoutMoves());
    }

    public function api(Columns $repair): ApiAccess
    {
        return ApiAccess::read()->update()->action(Finish::class);
    }
}
