<?php

declare(strict_types=1);

use App\Models\Product;
use Carbon\CarbonImmutable;
use Carbon\WeekDay;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateRangePicker;
use Halogen\Form\Form;
use Halogen\Form\RelativeDate;
use Halogen\Form\TextInput;

use function Halogen\Form\field;

$product = new Columns(Product::class);

return [
    'forms/date-time-picker/date-range-picker-1' => Form::make([
        // #region forms/date-time-picker/date-range-picker-1
        DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at),
        // #endregion forms/date-time-picker/date-range-picker-1
    ]),
    'forms/date-time-picker/date-range-picker-3' => Form::make([
        // #region forms/date-time-picker/date-range-picker-3
        DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)->label('Sale window'),
        // #endregion forms/date-time-picker/date-range-picker-3
    ]),
    'forms/date-time-picker/date-range-picker-end-labels' => Form::make([
        // #region forms/date-time-picker/date-range-picker-end-labels
        DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)
            ->label('Sale')
            ->startLabel('Starts')
            ->endLabel('Ends'),
        // #endregion forms/date-time-picker/date-range-picker-end-labels
    ]),
    'forms/date-time-picker/date-range-picker-4' => Form::make([
        // #region forms/date-time-picker/date-range-picker-4
        DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)
            ->label('Sale')
            ->helperText('The store shows the sale price between these times.'),
        // #endregion forms/date-time-picker/date-range-picker-4
    ]),
    'forms/date-time-picker/date-range-picker-5' => Form::make([
        // #region forms/date-time-picker/date-range-picker-5
        DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)->required(),
        // #endregion forms/date-time-picker/date-range-picker-5
    ]),
    'forms/date-time-picker/date-range-picker-6' => Form::make([
        // #region forms/date-time-picker/date-range-picker-6
        DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)->withoutTime(),
        // #endregion forms/date-time-picker/date-range-picker-6
    ]),
    'forms/date-time-picker/date-range-picker-7' => Form::make([
        // #region forms/date-time-picker/date-range-picker-7
        DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)->withoutSeconds(),
        // #endregion forms/date-time-picker/date-range-picker-7
    ]),
    'forms/date-time-picker/date-range-picker-9' => Form::make([
        // #region forms/date-time-picker/date-range-picker-9
        // Black Friday runs on New York time, wherever your team works.
        DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)->timezone('America/New_York'),
        // #endregion forms/date-time-picker/date-range-picker-9
    ]),
    'forms/date-time-picker/date-range-picker-limits' => Form::make([
        // #region forms/date-time-picker/date-range-picker-limits
        DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)
            ->minDate(CarbonImmutable::parse('2026-11-01'))
            ->maxDate(CarbonImmutable::parse('2026-11-30'))
            ->disabledDates(CarbonImmutable::parse('2026-11-26')),
        // #endregion forms/date-time-picker/date-range-picker-limits
    ]),
    'forms/date-time-picker/date-range-picker-10' => Form::make([
        // #region forms/date-time-picker/date-range-picker-10
        DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)->afterDate(RelativeDate::Now),
        // #endregion forms/date-time-picker/date-range-picker-10
    ]),
    'forms/date-time-picker/date-range-picker-minutes-step' => Form::make([
        // #region forms/date-time-picker/date-range-picker-minutes-step
        DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)->minutesStep(15),
        // #endregion forms/date-time-picker/date-range-picker-minutes-step
    ]),
    'forms/date-time-picker/date-range-picker-calendar' => Form::make([
        // #region forms/date-time-picker/date-range-picker-calendar
        DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)->firstDayOfWeek(WeekDay::Monday),
        // #endregion forms/date-time-picker/date-range-picker-calendar
    ]),
    'forms/date-time-picker/date-range-picker-12' => Form::make([
        // #region forms/date-time-picker/date-range-picker-12
        TextInput::make($product->sale_price)->nullable()->prefix('$'),
        DateRangePicker::make($product->sale_starts_at, $product->sale_ends_at)
            ->visibleWhen(field($product->sale_price)->filled()),
        // #endregion forms/date-time-picker/date-range-picker-12
    ]),
];
