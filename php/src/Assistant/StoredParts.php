<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Halogen\Schema\Absent;
use Halogen\Schema\ActivityChange;
use Halogen\Schema\ConversationPart;
use Halogen\Schema\IconElement;
use Halogen\Schema\Map;
use Halogen\Schema\Proposal;
use Halogen\Schema\ProposalInput;
use Halogen\Schema\ProposalRecord;
use Halogen\Schema\StepStartMessagePart;
use Halogen\Schema\TextMessagePart;
use Halogen\Schema\TextState;
use Halogen\Schema\ToolApproval;
use Halogen\Schema\ToolCallState;
use Halogen\Schema\ToolMessagePart;
use UnexpectedValueException;

/**
 * Reads the parts of a message from the JSON that its row keeps.
 *
 * @internal
 */
final class StoredParts
{
    /** @return list<ConversationPart> */
    public static function read(string $json): array
    {
        $parts = json_decode($json, flags: JSON_THROW_ON_ERROR);

        return array_map(self::part(...), self::objects($parts));
    }

    /** @param list<ConversationPart> $parts */
    public static function write(array $parts): string
    {
        return json_encode($parts, JSON_THROW_ON_ERROR | JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_PRESERVE_ZERO_FRACTION);
    }

    public static function part(object $part): ConversationPart
    {
        $type = $part->type ?? null;

        return match ($type) {
            'step-start' => new StepStartMessagePart,
            'text' => new TextMessagePart(self::text($part, 'text'), isset($part->state) ? TextState::from(self::text($part, 'state')) : Absent::Property),
            'dynamic-tool' => new ToolMessagePart(
                input: new Map(self::entries($part->input ?? null)),
                state: ToolCallState::from(self::text($part, 'state')),
                toolCallId: self::text($part, 'toolCallId'),
                toolName: self::text($part, 'toolName'),
                approval: self::objectOr($part, 'approval', self::approval(...)),
                errorText: self::textOr($part, 'errorText'),
                output: self::objectOr($part, 'output', fn (object $output): StoredJson => new StoredJson($output)),
                title: self::textOr($part, 'title'),
            ),
            default => throw new UnexpectedValueException('A message holds a part of no known type.'),
        };
    }

    public static function proposal(object $proposal): Proposal
    {
        return new Proposal(
            expiresAt: self::text($proposal, 'expiresAt'),
            label: self::text($proposal, 'label'),
            records: array_map(self::record(...), self::objects($proposal->records ?? [])),
            summary: self::text($proposal, 'summary'),
            changes: isset($proposal->changes) ? array_map(self::change(...), self::objects($proposal->changes)) : Absent::Property,
            count: isset($proposal->count) && is_int($proposal->count) ? $proposal->count : Absent::Property,
            destructive: self::flagOr($proposal, 'destructive'),
            iconNodes: self::objectOr($proposal, 'iconNodes', self::drawings(...)),
            input: isset($proposal->input) ? array_map(self::input(...), self::objects($proposal->input)) : Absent::Property,
            undoable: self::flagOr($proposal, 'undoable'),
        );
    }

    private static function approval(object $approval): ToolApproval
    {
        return new ToolApproval(
            id: self::text($approval, 'id'),
            approved: self::flagOr($approval, 'approved'),
            descriptor: self::objectOr($approval, 'descriptor', self::proposal(...)),
            reason: self::textOr($approval, 'reason'),
        );
    }

    private static function record(object $record): ProposalRecord
    {
        return new ProposalRecord(self::text($record, 'title'), self::textOr($record, 'description'), self::textOr($record, 'url'));
    }

    private static function change(object $change): ActivityChange
    {
        return new ActivityChange(
            field: self::text($change, 'field'),
            label: self::text($change, 'label'),
            new: $change->new ?? null,
            old: $change->old ?? null,
            component: self::objectOr($change, 'component', fn (object $component): StoredJson => new StoredJson($component)),
            itemKeys: self::objectOr($change, 'itemKeys', fn (object $keys): Map => new Map(array_filter(get_object_vars($keys), is_string(...)))),
            masked: self::flagOr($change, 'masked'),
            optionLabels: self::objectOr($change, 'optionLabels', fn (object $labels): Map => new Map(get_object_vars($labels))),
            restorable: self::flagOr($change, 'restorable'),
        );
    }

    private static function input(object $input): ProposalInput
    {
        return new ProposalInput(
            field: self::text($input, 'field'),
            label: self::text($input, 'label'),
            value: $input->value ?? null,
            component: self::objectOr($input, 'component', fn (object $component): StoredJson => new StoredJson($component)),
        );
    }

    /** @return Map<list<IconElement>> */
    private static function drawings(object $drawings): Map
    {
        /** @var array<string, list<array{'circle'|'ellipse'|'line'|'path'|'polygon'|'polyline'|'rect', object}>> $stored */
        $stored = get_object_vars($drawings);

        return new Map(array_map(fn (array $elements): array => array_map(
            fn (array $element): IconElement => new IconElement($element[0], new Map(self::attributes($element[1]))),
            $elements,
        ), $stored));
    }

    /** @return array<string, string> */
    private static function attributes(object $attributes): array
    {
        /** @var array<string, string> */
        return get_object_vars($attributes);
    }

    private static function text(object $values, string $name): string
    {
        $value = get_object_vars($values)[$name] ?? null;

        return is_string($value) ? $value : throw new UnexpectedValueException("A stored part has no text [{$name}].");
    }

    private static function textOr(object $values, string $name): string|Absent
    {
        $value = get_object_vars($values)[$name] ?? null;

        return is_string($value) ? $value : Absent::Property;
    }

    private static function flagOr(object $values, string $name): bool|Absent
    {
        $value = get_object_vars($values)[$name] ?? null;

        return is_bool($value) ? $value : Absent::Property;
    }

    /**
     * @template T of object
     *
     * @param  callable(object): T  $read
     * @return T|Absent
     */
    private static function objectOr(object $values, string $name, callable $read): object
    {
        $value = get_object_vars($values)[$name] ?? null;

        return is_object($value) ? $read($value) : Absent::Property;
    }

    /** @return list<object> */
    private static function objects(mixed $values): array
    {
        return is_array($values) ? array_values(array_filter($values, is_object(...))) : [];
    }

    /** @return array<string, mixed> */
    private static function entries(mixed $value): array
    {
        /** @var array<string, mixed> */
        return is_object($value) ? get_object_vars($value) : [];
    }
}
