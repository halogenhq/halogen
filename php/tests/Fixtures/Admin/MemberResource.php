<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Admin;

use Halogen\Eloquent\Columns;
use Halogen\Form\Checkbox;
use Halogen\Form\DatePicker;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Member;
use Illuminate\Support\Facades\Date;

use function Halogen\Form\field;

/** @extends \Halogen\Resource<Member> */
final class MemberResource extends Resource
{
    protected string $model = Member::class;

    public function form(Columns $member): Form
    {
        return Form::make([
            TextInput::make($member->handle)->required()->unique()->disabledOn(Operation::Edit),
            TextInput::make($member->email)->email()->unique(),
            TextInput::make($member->password)->password()->requiredOn(Operation::Create),
            Textarea::make($member->bio)->maxLength(20),
            Textarea::make($member->quote)->nullable(),
            TextInput::make($member->age)->minValue(16)->maxValue(120),
            TextInput::make($member->plan)->default('free'),
            TextInput::make($member->website)->url()->nullable()
                ->visibleWhen(field($member->plan)->eq('pro'))->requiredWhen(field($member->subscribed)->isTrue()),
            Toggle::make($member->subscribed),
            Checkbox::make($member->agreed)->accepted(),
            DateTimePicker::make($member->joined_at)->timezone('Asia/Tokyo')->minDate(Date::create(2026)),
            DatePicker::make($member->renews_at),
            DateTimePicker::make($member->born_on),
            TextInput::make($member->note)->nullable()->readOnly(),
        ]);
    }

    public function table(Columns $member): Table
    {
        return Table::make([
            TextColumn::make($member->handle),
            TextColumn::make($member->born_on)->date(),
        ])->recordActions([ResetMember::class]);
    }
}
