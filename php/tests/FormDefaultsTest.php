<?php

declare(strict_types=1);

use Halogen\Eloquent\Columns;
use Halogen\Form\DateRangePicker;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Field;
use Halogen\Form\FormDefaults;
use Halogen\Form\TagsInput;
use Halogen\Form\TextInput;
use Halogen\Form\TimePicker;
use Halogen\Panel;
use Halogen\PanelDefinition;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;
use Halogen\Tests\Fixtures\Agenda\Talk;
use Halogen\Tests\PanelTestCase;

uses(PanelTestCase::class);

it('gives each field what the panel sets for its forms, unless the field says otherwise', function () {
    $talk = new Columns(Talk::class);
    $settings = fn (Field $field): array => array_intersect_key((array) json_decode((string) json_encode($field->toSchema()), true), ['withoutSeconds' => true, 'liveValidation' => true]);

    expect(TextInput::make($talk->title)->clean(' Rust '))->toBe('Rust')
        ->and($settings(DateTimePicker::make($talk->starts_at)))->toBe([]);

    app()->instance(PanelDefinition::class, Panel::make('agenda')->renderer(PlainRenderer::class)->accessFor('open-admin')
        ->formDefaults(FormDefaults::make()->withoutTrim()->withoutSeconds()->liveValidation())->definition());

    expect(TextInput::make($talk->title)->clean(' Rust '))->toBe(' Rust ')
        ->and(TextInput::make($talk->title)->trim()->clean(' Rust '))->toBe('Rust')
        ->and(TagsInput::separated($talk->title, ',')->clean([' Rust ', '']))->toBe([' Rust '])
        ->and(TagsInput::separated($talk->title, ',')->trim()->clean([' Rust ', ' ']))->toBe(['Rust'])
        ->and(TagsInput::separated($talk->title, ',')->trim()->stripCharacters('#', '@')->clean([' #Rust ', '@#']))->toBe(['Rust'])
        ->and($settings(DateTimePicker::make($talk->starts_at)))->toEqual(['liveValidation' => true, 'withoutSeconds' => true])
        ->and($settings(TimePicker::make($talk->title)))->toEqual(['liveValidation' => true, 'withoutSeconds' => true])
        ->and($settings(DateTimePicker::make($talk->starts_at)->withoutTime()))->toBe(['liveValidation' => true])
        ->and($settings(DateTimePicker::make($talk->starts_at)->seconds()->withoutLiveValidation()))->toBe([]);
    foreach (DateRangePicker::make($talk->starts_at, $talk->starts_at)->seconds()->fields() as $end) {
        expect($settings($end))->toBe(['liveValidation' => true]);
    }
});
