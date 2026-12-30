<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Admin\Items\Speaker;
use App\Models\Meetup;
use Halogen\Eloquent\Columns;
use Halogen\Form\FormState;
use Halogen\Form\Repeater;
use Halogen\Form\TextInput;

/** The speakers that a modal adds at the end of a meetup's lineup. A keynote speaker leaves their email on the meetup's own form. */
final class Lineup
{
    // As a meetup's form allows.
    public const int SIZE = 8;

    /**
     * @param  Columns<AddSpeakersInput>  $input
     * @return Repeater<Speaker>
     */
    public static function field(Columns $input): Repeater
    {
        return Repeater::make($input->speakers, Speaker::class, fn (Columns $speaker): array => [
            TextInput::make($speaker->name)->required()->maxLength(100)->liveOnBlur()->afterStateUpdated(fn (FormState $state) => self::fillTalk($state, $speaker)),
            TextInput::make($speaker->topic)->required(),
            TextInput::make($speaker->minutes)->required()->minValue(5)->maxValue(120),
        ])
            ->columns(2)
            ->itemLabel(fn (Columns $speaker) => $speaker->name)
            ->addActionLabel(__('Add speaker'))
            ->minItems(1)
            ->maxItems(self::SIZE)
            // They go at the end, whatever their order in the modal.
            ->withoutReordering();
    }

    /** @param list<array{name: string, topic: string, minutes: int}> $speakers */
    public static function extend(Meetup $meetup, array $speakers): void
    {
        $added = array_map(fn (array $speaker): array => get_object_vars(new Speaker(...$speaker)), $speakers);
        $meetup->forceFill(['speakers' => [...$meetup->speakers, ...$added]])->save();
    }

    /**
     * Gives a speaker who is in a lineup already the talk of their last meetup, unless the organiser wrote one.
     *
     * @param  Columns<Speaker>  $speaker
     */
    private static function fillTalk(FormState $state, Columns $speaker): void
    {
        $name = $state->get($speaker->name);
        if (blank($name) || filled($state->get($speaker->topic))) {
            return;
        }
        $talks = Meetup::query()->latest('starts_at')->limit(50)->get()->flatMap(fn (Meetup $meetup): array => $meetup->speakers);
        $talk = $talks->firstWhere('name', $name);
        if ($talk !== null) {
            $state->set($speaker->topic, $talk['topic'])->set($speaker->minutes, $talk['minutes']);
        }
    }
}
