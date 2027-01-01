<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Workshop;

use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

use function Halogen\Form\field;

/** @extends \Halogen\Resource<Repair> */
final class RepairResource extends Resource
{
    /** @var (Closure(Columns<Repair>): Table)|null */
    public static ?Closure $table = null;

    protected string $model = Repair::class;

    public function recordTitle(Columns $repair): Column
    {
        return $repair->title;
    }

    public function form(Columns $repair): Form
    {
        return Form::make([
            TextInput::make($repair->title)->required()->maxLength(20),
            TextInput::make($repair->minutes)->integer()->minValue(1),
            TextInput::make($repair->fee)->numeric(),
            Toggle::make($repair->paid),
            Select::enum($repair->stage),
            Select::relationship($repair->mechanic->name),
            TextInput::make($repair->code)->unique()->visibleFor('seeCode'),
            DateTimePicker::make($repair->due_at),
            DateTimePicker::make($repair->ends_at)->hiddenWhen(field($repair->title)->eq('Open-ended')),
        ]);
    }

    public function table(Columns $repair): Table
    {
        return self::$table === null ? Table::make([TextColumn::make($repair->title)]) : (self::$table)($repair);
    }
}
