<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Admin;

use Halogen\Eloquent\Columns;
use Halogen\Form\CheckboxList;
use Halogen\Form\CodeEditor;
use Halogen\Form\ColorPicker;
use Halogen\Form\DateRangePicker;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\IconPicker;
use Halogen\Form\KeyValue;
use Halogen\Form\OneTimeCodeInput;
use Halogen\Form\PhoneInput;
use Halogen\Form\Radio;
use Halogen\Form\Select;
use Halogen\Form\Slider;
use Halogen\Form\TagsInput;
use Halogen\Form\TextInput;
use Halogen\Form\TimePicker;
use Halogen\Form\ToggleButtons;
use Halogen\Resource;
use Halogen\Schema\ColorFormat;
use Halogen\Schema\Icon;
use Halogen\Schema\Language;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Tests\Fixtures\Models\Meetup;
use Illuminate\Support\Facades\Date;

/** @extends \Halogen\Resource<Meetup> */
final class MeetupResource extends Resource
{
    protected string $model = Meetup::class;

    public function form(Columns $meetup): Form
    {
        return Form::make([
            ToggleButtons::enum($meetup->format),
            Select::enum($meetup->levels)->multiple(),
            Select::make($meetup->seats)->options([20 => 'Small', 50 => 'Large'])->optionGroups(['Halls' => [400 => 'The hall']]),
            CheckboxList::make($meetup->rooms)->options([1 => 'First floor', 2 => 'Second floor'])->maxItems(1),
            Radio::boolean($meetup->is_free),
            CheckboxList::make($meetup->topics)->options(['rust' => 'Rust', 'go' => 'Go', 'php' => 'PHP'])->disabledOptions('go')
                ->disabledOptionsUsing(fn (string $value): bool => $value === 'php' && config('meetups.without_php') === true),
            Select::country($meetup->country)->nullable(),
            Select::timeZone($meetup->time_zone)->defaultUsing(fn (): mixed => config('meetups.time_zone')),
            Select::language($meetup->languages)->multiple()->only('en', 'pt-BR'),
            TagsInput::make($meetup->tags)->maxItems(3)->maxItemsForProcessing(5),
            TagsInput::separated($meetup->keywords, ',')->nullable(),
            KeyValue::make($meetup->links),
            KeyValue::make($meetup->sponsors)->reorderable(),
            ColorPicker::make($meetup->color)->nullable(),
            ColorPicker::make($meetup->tint)->format(ColorFormat::Oklch),
            IconPicker::make($meetup->icon)->only(Icon::Mic, Icon::Coffee)->default(Icon::Mic),
            Slider::make($meetup->noise)->maxValue(10),
            Slider::range($meetup->ages)->nullable()->minValue(16)->maxValue(99),
            CodeEditor::make($meetup->markup)->language(Language::Json),
            OneTimeCodeInput::make($meetup->door_code)->nullable()->length(4),
            PhoneInput::make($meetup->phone)->nullable()->defaultCountry('VN')->only('VN', 'SG')->unique(),
            TimePicker::make($meetup->opens_at)->minTime('07:00')->maxTime('22:00')->minutesStep(15),
            DateTimePicker::make($meetup->party_at)->withoutTimezone()->minDate(Date::create(2026)),
            DateRangePicker::make($meetup->starts_at, $meetup->ends_at)->timezone('Asia/Tokyo')->minutesStep(30)->disabledDates(Date::create(2026, 12, 25)),
            TextInput::make($meetup->serial)->nullable()->mask('99-a*'),
        ]);
    }

    public function table(Columns $meetup): Table
    {
        return Table::make([
            TextColumn::make($meetup->country)->countryName(),
        ]);
    }
}
