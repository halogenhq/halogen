<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Admin;

use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\FormState;
use Halogen\Form\RelativeDate;
use Halogen\Form\RuleKind;
use Halogen\Form\Select;
use Halogen\Form\TagsInput;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Booking;
use Halogen\Tests\Fixtures\Models\Member;
use Illuminate\Database\Query\Builder;
use Illuminate\Support\Str;

use function Halogen\Form\field;

/** @extends \Halogen\Resource<Booking> */
final class BookingResource extends Resource
{
    protected string $model = Booking::class;

    public function form(Columns $booking): Form
    {
        return Form::make([
            Select::relationship($booking->member->handle)->afterStateUpdated(function (FormState $state) use ($booking): void {
                $member = Member::query()->find($state->get($booking->member_id));
                $state->set($booking->capacity, $member?->age)->set($booking->status, 'taken')
                    ->setOptions($booking->code, ['a' => 'A'])->setRequired($booking->code, true)->setHidden($booking->pin, true);
            }),
            TextInput::make($booking->title)->required()->minLength(3)->maxLength(10)->notOneOf('admin', 'feed')->afterStateUpdated(
                fn (FormState $state) => $state->set($booking->price, $state->get($booking->price) === 5 ? 500 : 0)->set($booking->starts_at, now()),
            )->liveOnBlur(),
            TextInput::make($booking->code)->nullable()->alphaNum()->regex('^[a-z]')->validationAttribute('door code')
                ->uniqueWhere(fn (Builder $query) => $query->whereNull('member_id')->orWhere('member_id', 7))
                ->validationMessage(RuleKind::Unique, 'Another booking has this :attribute.')->liveValidation(),
            TextInput::make($booking->email)->email()->dehydrateStateUsing(fn (string $email): string => Str::lower($email))
                ->uniqueIn((new Columns(Member::class))->email)->different($booking->backup_email),
            TextInput::make($booking->backup_email)->withoutTrim()->requiredWith($booking->reserved)->requiredIf($booking->paid, true),
            TextInput::make($booking->postal_code)->nullable()->integer()->minLength(5)->maxLength(6)->stripCharacters(' ', '-'),
            TextInput::make($booking->handle)->nullable()->existsInWhere((new Columns(Member::class))->handle, fn (Builder $query) => $query->where('plan', 'pro')),
            Toggle::make($booking->paid),
            TextInput::make($booking->price)->minValue(10)->multipleOf(5)->requiredWhen(field($booking->paid)->isTrue())->prohibitedUnless($booking->paid, true)
                ->formatStateUsing(fn (?int $cents): ?int => $cents === null ? null : intdiv($cents, 100))
                ->mutateDehydratedStateUsing(fn (int|string $price): int => (int) $price * 100),
            TextInput::make($booking->capacity),
            TextInput::make($booking->reserved)->lte($booking->capacity),
            DateTimePicker::make($booking->starts_at)->afterDate(RelativeDate::Now),
            DateTimePicker::make($booking->closes_at)->beforeOrEqual($booking->starts_at),
            DateTimePicker::make($booking->announced_on)->afterDate(RelativeDate::Today),
            TagsInput::make($booking->tags)->maxItemsForProcessing(4)->tagRules(['alpha_dash', 'max:5']),
            Textarea::make($booking->remarks)->nullable()->startsWith('Hi', 'Hello')->visibleOn(Operation::Edit),
            TextInput::make($booking->status)->default('new')->editableFor('approve'),
            TextInput::make($booking->pin)->password()->nullable()->confirmed(),
            TextInput::make($booking->input('pin_confirmation'))->password(),
            Select::relationship($booking->guest->handle)->createOptionForm()->editOptionForm()->tableSelect()->editableFor('approve'),
            Select::relationship($booking->rebooked->title)->createOptionForm()->editOptionForm(),
            TextInput::make($booking->input('current_password'))->password()->currentPassword()->requiredWith($booking->pin),
        ]);
    }

    public function table(Columns $booking): Table
    {
        return Table::make([TextColumn::make($booking->title)]);
    }
}
