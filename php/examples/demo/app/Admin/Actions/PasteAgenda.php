<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Models\Meetup;
use Halogen\Action\Definition;
use Halogen\Action\FormAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Form\Textarea;
use Halogen\Schema\Icon;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;

/**
 * Adds slots to a meetup's agenda from the running order that an organiser mailed, a slot a line. The editor checks them
 * in the form before the save writes them.
 *
 * @extends FormAction<Meetup, PasteAgendaInput>
 */
final class PasteAgenda extends FormAction
{
    public function ability(): string
    {
        return 'setProgramme';
    }

    public function definition(Definition $action): Definition
    {
        return $action
            ->label(__('Paste agenda'))
            ->icon(Icon::ClipboardList)
            ->schema(PasteAgendaInput::class, fn (Columns $input): array => [
                Textarea::make($input->lines)
                    ->label(__('Agenda'))
                    ->helperText(__('One slot a line, as in 18:30 Doors open'))
                    ->required()
                    ->maxLength(5000)
                    ->rows(8),
            ])
            ->modalSubmitActionLabel(__('Add slots'));
    }

    /** @param Columns<Meetup> $meetup */
    public function handle(FormState $state, Columns $meetup, PasteAgendaInput $input): null
    {
        foreach (explode("\n", $input->lines) as $line) {
            $line = Str::squish($line);
            if ($line === '') {
                continue;
            }
            $isSlot = preg_match('/^(([01]?\d|2[0-3]):[0-5]\d) (.+)$/u', $line, $slot) === 1;
            throw_unless($isSlot, self::refused(__('Start each line with a time, as in 18:30 Doors open')));
            $isAdded = $state->addItem($meetup->agendaItems, fn (FormState $added, Columns $item): FormState => $added
                ->set($item->title, $slot[3])
                ->set($item->starts_at, Str::padLeft($slot[1], 5, '0').':00'));
            throw_unless($isAdded, self::refused(__('The agenda has no room for all these slots')));
        }

        return null;
    }

    private static function refused(string $message): ValidationException
    {
        return ValidationException::withMessages(['lines' => $message]);
    }
}
