<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Halogen\Schema\ConversationPart;
use Halogen\Schema\ToolMessagePart;
use Halogen\Schema\UndoneRun;
use Illuminate\Support\Carbon;
use Illuminate\Support\Facades\Date;

/**
 * What the user's undos did with the calls that they approved.
 *
 * @internal
 */
final class UndoneCalls
{
    /**
     * A call as the page loads it, without an offer that was used or that lapsed.
     *
     * @param  array<string, UndoneRun>  $undone
     */
    public static function settled(ConversationPart $part, array $undone): ConversationPart
    {
        // A summary alone has an offer: a screen and a suggestion save nothing.
        if (! $part instanceof ToolMessagePart || ! $part->output instanceof StoredJson || ! is_string(data_get($part->output->value, 'summary'))) {
            return $part;
        }
        $did = $undone[$part->toolCallId] ?? null;
        $expires = data_get($part->output->value, 'undo.expiresAt');
        if ($did === null && (! is_string($expires) || Date::now()->lt(Carbon::parse($expires)))) {
            return $part;
        }
        $output = $part->output->with(['undone' => $did, 'undo' => null, 'notification' => self::withoutOffer($part->output->value)]);

        return new ToolMessagePart($part->input, $part->state, $part->toolCallId, $part->toolName, $part->approval, $part->errorText, $output, $part->title);
    }

    /**
     * What the next message tells the model of the undos since the last one, with the calls that it names.
     *
     * @param  list<ConversationMessage>  $rows  Oldest first.
     * @return array{string, list<string>}
     */
    public static function note(array $rows): array
    {
        $steps = array_map(fn (ConversationMessage $row): Steps => Steps::read($row->steps), $rows);
        $told = array_merge(...array_map(fn (Steps $asked): array => $asked->told, $steps));
        $calls = $names = [];
        foreach ($rows as $at => $row) {
            $undone = $at === 0 ? [] : $steps[$at - 1]->undone;
            foreach ($undone === [] ? [] : $row->shownParts() as $part) {
                $did = $part instanceof ToolMessagePart ? $undone[$part->toolCallId] ?? null : null;
                if ($part instanceof ToolMessagePart && $did !== null && $did->restored > 0 && ! in_array($part->toolCallId, $told, true)) {
                    $calls[] = self::named($part, $did);
                    $names[] = $part->toolCallId;
                }
            }
        }
        if ($calls === []) {
            return ['', []];
        }
        // The model wrote the arguments, so none of them may close the block that the note is in.
        $calls = json_encode($calls, JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_HEX_TAG | JSON_HEX_AMP);

        return ["The user undid these calls after they ran: {$calls}. Each `restored` record has the values that it had before the call, a `kept` one changed since and a `refused` one couldn't be put back, so both keep what the call left. Read a record again before you say what it holds.", $names];
    }

    private static function withoutOffer(object $output): ?object
    {
        $toast = data_get($output, 'notification');
        $actions = data_get($toast, 'actions');
        if (! is_object($toast) || ! is_array($actions)) {
            return is_object($toast) ? $toast : null;
        }
        $offered = data_get($output, 'undo.action', 'undo');
        $left = array_values(array_filter($actions, fn (mixed $action): bool => data_get($action, 'name') !== $offered));

        return $left === [] ? null : (object) [...get_object_vars($toast), 'actions' => $left];
    }

    /** @return array<string, mixed> */
    private static function named(ToolMessagePart $call, UndoneRun $did): array
    {
        $input = $call->input->entries;
        $keys = $input['keys'] ?? null;

        return [
            'tool' => $call->toolName,
            ...array_intersect_key($input, ['resource' => true, 'action' => true]),
            ...(is_array($keys) && count($keys) === 1 ? ['key' => array_values($keys)[0]] : []),
            'restored' => $did->restored,
            'kept' => $did->kept,
            'refused' => $did->refused,
        ];
    }
}
