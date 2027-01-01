<?php

declare(strict_types=1);

namespace Halogen\Tests\Parity;

use Halogen\Action\Action;
use Halogen\Action\BoundAction;
use Halogen\Action\BoundActions;
use Halogen\Action\FormAction;
use Halogen\Action\Item;
use Halogen\Action\UrlAction;
use Halogen\Entries\Infolist;
use Halogen\Entries\ShownInfolist;
use Halogen\Form\Form;
use Halogen\Form\ShownForm;
use Halogen\Http\ActionSchema;
use Halogen\Schema\Absent;
use Halogen\Schema\EntryAction;
use Halogen\Schema\FormAction as FormActionSchema;
use Halogen\Schema\RecordActionState;
use Halogen\Schema\SectionAction;
use Halogen\Tests\Contract\Contract;
use stdClass;

/**
 * @phpstan-type Accepted array{language: string, file: string, replace: array<string, mixed>, note: string}
 * @phpstan-type Missing array{language: string, file: string, phase: string}
 */
final class Corpus
{
    /** @return list<array<array-key, mixed>> */
    public static function cases(string $file): array
    {
        /** @var array{cases: list<array<array-key, mixed>>} $corpus */
        $corpus = self::read("conformance/corpus/v1/{$file}.json");

        return $corpus['cases'];
    }

    /** @return list<string> */
    public static function files(): array
    {
        return array_map(fn (string $name): string => basename($name, '.json'), array_keys(Contract::files('conformance/corpus/v1')));
    }

    /** @return list<Missing> */
    public static function missing(): array
    {
        /** @var array{missing: list<Missing>} $list */
        $list = self::read('conformance/parity/known-missing.json');

        return array_values(array_filter($list['missing'], fn (array $entry): bool => $entry['language'] === 'php'));
    }

    /** @return list<Accepted> */
    public static function accepted(): array
    {
        /** @var array{accepted: list<Accepted>} $list */
        $list = self::read('conformance/parity/accepted.json');

        return array_values(array_filter($list['accepted'], fn (array $entry): bool => $entry['language'] === 'php'));
    }

    /** @return array<array-key, mixed> The JSON as arrays, but for an empty object. */
    public static function decode(mixed $value): array
    {
        /** @var array<array-key, mixed> */
        return self::plain(json_decode(json_encode($value, JSON_THROW_ON_ERROR), flags: JSON_THROW_ON_ERROR));
    }

    /** @return array<array-key, mixed> */
    public static function form(Form $form): array
    {
        return self::decode($form->toSchema(new ShownForm($form->fields, fn (): bool => true, self::actions(...))));
    }

    /** @return array<array-key, mixed> */
    public static function infolist(Infolist $infolist): array
    {
        return self::decode($infolist->toSchema(new ShownInfolist(new Post, fn (): bool => true, self::recordActions(...))));
    }

    /**
     * @param  list<Item|class-string<Action<*, *>>>  $items
     * @return list<EntryAction>
     */
    private static function recordActions(array $items): array
    {
        return array_map(function (BoundAction $action): EntryAction {
            $url = $action->definition instanceof UrlAction ? $action->definition->url : null;
            $url = $url === null ? null : $url(new Post);

            return new EntryAction(app(ActionSchema::class)->one(Declarations::posts(), $action), new RecordActionState(url: is_string($url) ? $url : Absent::Property));
        }, BoundActions::of($items, Post::class, app())->all());
    }

    /**
     * @param  list<Item|class-string<FormAction<*, *>>>  $items
     * @return list<FormActionSchema|SectionAction>
     */
    private static function actions(array $items): array
    {
        return app(ActionSchema::class)->drawn(Declarations::posts(), $items);
    }

    /**
     * Where two values differ, by JSON pointer.
     *
     * @return array<string, array{expected: mixed, built: mixed}>
     */
    public static function differences(mixed $expected, mixed $built, string $at = ''): array
    {
        if (is_array($expected) && is_array($built) && array_is_list($expected) === array_is_list($built)) {
            $differences = [];
            foreach (array_keys($expected + $built) as $key) {
                $differences += self::differences(
                    array_key_exists($key, $expected) ? $expected[$key] : 'absent',
                    array_key_exists($key, $built) ? $built[$key] : 'absent',
                    "{$at}/{$key}",
                );
            }

            return $differences;
        }
        $isNumber = fn (mixed $value): bool => is_int($value) || is_float($value);
        // JSON has one kind of number.
        $isSame = $isNumber($expected) && $isNumber($built) || $expected instanceof stdClass && $built instanceof stdClass
            ? $expected == $built
            : $expected === $built;

        return $isSame ? [] : [$at => ['expected' => $expected, 'built' => $built]];
    }

    /** @return array<array-key, mixed> */
    private static function read(string $path): array
    {
        return self::decode(json_decode((string) file_get_contents(Contract::root()."/{$path}"), flags: JSON_THROW_ON_ERROR));
    }

    private static function plain(mixed $value): mixed
    {
        if ($value instanceof stdClass && (array) $value !== []) {
            $value = (array) $value;
        }

        return is_array($value) ? array_map(self::plain(...), $value) : $value;
    }
}
