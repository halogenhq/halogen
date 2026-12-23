<?php

declare(strict_types=1);

namespace Halogen\Form;

use DateTimeInterface;
use Halogen\Action\Input;
use Halogen\Eloquent\Column;
use Illuminate\Database\Eloquent\Model;

final class DatePicker
{
    /**
     * Picks a date alone. A column of a date and a time then holds its midnight in UTC, so that every time zone reads the
     * same date.
     *
     * @param  Column<Model|Input, DateTimeInterface>  $column
     */
    public static function make(Column $column): DateTimePicker
    {
        return DateTimePicker::make($column)->withoutTime();
    }
}
