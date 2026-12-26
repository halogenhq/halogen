<?php

declare(strict_types=1);

use Halogen\Action\UrlAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateRangePicker;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Markdown;
use Halogen\Form\RelativeDate;
use Halogen\Form\SubmittedForm;
use Halogen\Form\TextInput;
use Halogen\I18n\Catalogs;
use Halogen\PanelDefinition;
use Halogen\Panels;
use Halogen\Table\Table;
use Halogen\Tests\CommunityTestCase;
use Halogen\Tests\Fixtures\Models\Booking;

uses(CommunityTestCase::class);

$booking = new Columns(Booking::class);

it('leaves PHP no cycle to collect', function (Closure $use) {
    app()->instance(PanelDefinition::class, app(Panels::class)->get('community'));
    $use();
    gc_collect_cycles();
    gc_disable();
    try {
        $use();
        expect(gc_collect_cycles())->toBe(0);
    } finally {
        gc_enable();
    }
})->with([
    'a link' => [fn () => UrlAction::make('Docs')->url('/docs')],
    'a table without links' => [fn () => Table::make([])->withoutRecordUrl()],
    'a range' => [fn () => DateRangePicker::make($booking->starts_at, $booking->closes_at)],
    'a text beside another' => [fn () => TextInput::make($booking->title)->rules(['ascii'])->prohibited()->same($booking->code)->confirmed()],
    'a date beside another' => [fn () => DateTimePicker::make($booking->closes_at)->after($booking->starts_at)->afterDate(RelativeDate::Now)],
    'a catalog' => [fn () => app()->build(Catalogs::class)->of(app(PanelDefinition::class), 'en')->message('auth.login.failed')],
    // Run without a validator, since Laravel's `ClosureValidationRule` and its validator hold each other.
    'a refused value' => [function () use ($booking): void {
        $field = DateTimePicker::make($booking->closes_at)->after($booking->starts_at);
        $form = new SubmittedForm(['closes_at' => '2026-12-01T00:00:00', 'starts_at' => '2026-12-02T00:00:00'], [], ['starts_at' => 'start']);
        $refusals = [];
        foreach ($field->rulesBeside($form) as $rule) {
            assert($rule instanceof Closure);
            $rule('closes_at', '2026-12-01T00:00:00', function (string $message) use (&$refusals): void {
                $refusals[] = $message;
            });
        }
        expect($refusals)->toHaveCount(1);
    }],
]);

it('keeps no text that it converted', function () {
    $long = str_repeat("A line.\n\n", 5_000);
    Markdown::make($long)->toHtml();
    Markdown::make('Short.')->toHtml();
    gc_collect_cycles();
    $before = memory_get_usage();
    Markdown::make($long)->toHtml();
    gc_collect_cycles();

    expect(memory_get_usage() - $before)->toBeLessThan(500_000);
});
