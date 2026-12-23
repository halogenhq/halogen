<?php

declare(strict_types=1);

use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Carbon\CarbonImmutable;
use Carbon\WeekDay;
use Docs\Models\Pickup;
use Halogen\Eloquent\Columns;
use Halogen\Form\DatePicker;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\RelativeDate;
use Halogen\Form\TimePicker;
use Halogen\Schema\Icon;

$customer = new Columns(Customer::class);
$product = new Columns(Product::class);
$order = new Columns(Order::class);
$pickup = new Columns(Pickup::class);

return [
    'forms/date-time-picker/1' => Form::make([
        // #region forms/date-time-picker/1
        DateTimePicker::make($order->shipped_at),
        // #endregion forms/date-time-picker/1
    ]),
    'forms/date-time-picker/3' => Form::make([
        // #region forms/date-time-picker/3
        DatePicker::make($customer->birthday)->helperText('The shop sends a coupon on the day.'),
        // #endregion forms/date-time-picker/3
    ]),
    'forms/date-time-picker/without-time' => Form::make([
        // #region forms/date-time-picker/without-time
        DateTimePicker::make($product->sale_starts_at)->withoutTime(),
        // #endregion forms/date-time-picker/without-time
    ]),
    'forms/date-time-picker/without-seconds' => Form::make([
        // #region forms/date-time-picker/without-seconds
        DateTimePicker::make($order->shipped_at)->withoutSeconds(),
        // #endregion forms/date-time-picker/without-seconds
    ]),
    'forms/date-time-picker/6' => Form::make([
        // #region forms/date-time-picker/6
        // The warehouse hands parcels to the carrier on Chicago time.
        DateTimePicker::make($order->shipped_at)->timezone('America/Chicago'),
        // #endregion forms/date-time-picker/6
    ]),
    'forms/date-time-picker/wall-time' => Form::make([
        // #region forms/date-time-picker/wall-time
        DateTimePicker::make($pickup->collect_at)->withoutTimezone()->required(),
        // #endregion forms/date-time-picker/wall-time
    ]),
    'forms/date-time-picker/7' => Form::make([
        // #region forms/date-time-picker/7
        DateTimePicker::make($product->sale_starts_at)
            ->minDate(CarbonImmutable::parse('2026-11-01'))
            ->maxDate(CarbonImmutable::parse('2026-11-30')),
        // #endregion forms/date-time-picker/7
    ]),
    'forms/date-time-picker/10' => Form::make([
        // #region forms/date-time-picker/10
        // The carrier doesn't collect on public holidays.
        DateTimePicker::make($order->shipped_at)
            ->disabledDates(CarbonImmutable::parse('2026-12-25'), CarbonImmutable::parse('2027-01-01')),
        // #endregion forms/date-time-picker/10
    ]),
    'forms/date-time-picker/8' => Form::make([
        // #region forms/date-time-picker/8
        DateTimePicker::make($product->sale_starts_at)->afterDate(RelativeDate::Now),
        // #endregion forms/date-time-picker/8
    ]),
    'forms/date-time-picker/before-date' => Form::make([
        // #region forms/date-time-picker/before-date
        DateTimePicker::make($order->placed_at)->beforeDate(RelativeDate::Now)->required(),
        // #endregion forms/date-time-picker/before-date
    ]),
    'forms/date-time-picker/9' => Form::make([
        // #region forms/date-time-picker/9
        DateTimePicker::make($product->sale_starts_at),
        DateTimePicker::make($product->sale_ends_at)->afterOrEqual($product->sale_starts_at),
        // #endregion forms/date-time-picker/9
    ]),
    'forms/date-time-picker/before' => Form::make([
        // #region forms/date-time-picker/before
        DateTimePicker::make($product->sale_starts_at)->before($product->sale_ends_at),
        DateTimePicker::make($product->sale_ends_at),
        // #endregion forms/date-time-picker/before
    ]),
    'forms/date-time-picker/11' => Form::make([
        // #region forms/date-time-picker/11
        DateTimePicker::make($product->sale_starts_at)->minutesStep(15),
        // #endregion forms/date-time-picker/11
    ]),
    'forms/date-time-picker/12' => Form::make([
        // #region forms/date-time-picker/12
        DateTimePicker::make($order->shipped_at)->firstDayOfWeek(WeekDay::Monday),
        // #endregion forms/date-time-picker/12
    ]),
    'forms/date-time-picker/prefix-icon' => Form::make([
        // #region forms/date-time-picker/prefix-icon
        DateTimePicker::make($order->shipped_at)->prefixIcon(Icon::Truck),
        // #endregion forms/date-time-picker/prefix-icon
    ]),
    'forms/date-time-picker/suffix-icon' => Form::make([
        // #region forms/date-time-picker/suffix-icon
        DateTimePicker::make($order->shipped_at)->suffixIcon(Icon::Truck),
        // #endregion forms/date-time-picker/suffix-icon
    ]),
    'forms/date-time-picker/native' => Form::make([
        // #region forms/date-time-picker/native
        DateTimePicker::make($order->shipped_at)->native(),
        // #endregion forms/date-time-picker/native
    ]),
    'forms/date-time-picker/4' => Form::make([
        // #region forms/date-time-picker/4
        DateTimePicker::make($product->sale_starts_at)->withoutTime()->default(CarbonImmutable::parse('2027-11-26')),
        // #endregion forms/date-time-picker/4
    ]),
    'forms/date-time-picker/5' => Form::make([
        // #region forms/date-time-picker/5
        // A phone order is placed as the call ends.
        DateTimePicker::make($order->placed_at)->defaultUsing(fn () => now()),
        // #endregion forms/date-time-picker/5
    ]),
    'forms/date-time-picker/time-picker-1' => Form::make([
        // #region forms/date-time-picker/time-picker-1
        TimePicker::make($order->deliver_after)->helperText('When the customer is home to take the parcel.'),
        // #endregion forms/date-time-picker/time-picker-1
    ]),
    'forms/date-time-picker/time-picker-bounds' => Form::make([
        // #region forms/date-time-picker/time-picker-bounds
        // Couriers deliver from 8 am to 8 pm.
        TimePicker::make($order->deliver_after)->minTime('08:00')->maxTime('20:00')->minutesStep(30),
        // #endregion forms/date-time-picker/time-picker-bounds
    ]),
    'forms/date-time-picker/time-picker-6' => Form::make([
        // #region forms/date-time-picker/time-picker-6
        TimePicker::make($order->deliver_after)->minutesStep(15),
        // #endregion forms/date-time-picker/time-picker-6
    ]),
    'forms/date-time-picker/time-picker-4' => Form::make([
        // #region forms/date-time-picker/time-picker-4
        TimePicker::make($order->deliver_after)->withoutSeconds(),
        // #endregion forms/date-time-picker/time-picker-4
    ]),
    'forms/date-time-picker/time-picker-7' => Form::make([
        // #region forms/date-time-picker/time-picker-7
        TimePicker::make($order->deliver_after)->withoutSeconds()->native(),
        // #endregion forms/date-time-picker/time-picker-7
    ]),
    'forms/date-time-picker/time-picker-3' => Form::make([
        // #region forms/date-time-picker/time-picker-3
        TimePicker::make($order->deliver_after)->default('17:00'),
        // #endregion forms/date-time-picker/time-picker-3
    ]),
    'forms/date-time-picker/seconds' => Form::make([
        // #region forms/date-time-picker/seconds
        DateTimePicker::make($order->shipped_at)->seconds(),
        // #endregion forms/date-time-picker/seconds
    ]),
    'forms/date-time-picker/time-picker-5' => Form::make([
        // #region forms/date-time-picker/time-picker-5
        TimePicker::make($order->deliver_after)->seconds(),
        // #endregion forms/date-time-picker/time-picker-5
    ]),
];
