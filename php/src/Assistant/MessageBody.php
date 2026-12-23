<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Halogen\Http\Catalog;
use Halogen\Schema\Absent;
use Halogen\Schema\ApprovalAnswer;
use Illuminate\Http\Exceptions\HttpResponseException;
use Illuminate\Http\Request;

/**
 * What the browser sends to a conversation. A member that the body doesn't take refuses it, so that nothing beside an
 * approval reads as its arguments.
 *
 * @internal
 */
final class MessageBody
{
    private const int TEXT = 10_000;

    private const int TITLE = 255;

    private const int SHARED = 10;

    private const int REASON = 1000;

    /** @return array{string, list<SharedItem>} */
    public static function message(Request $request): array
    {
        $body = self::object($request, ['text', 'context']);
        // Laravel turns an empty text to null.
        $text = array_key_exists('text', $body) ? $body['text'] ?? '' : null;
        $context = $body['context'] ?? [];
        if (! is_string($text) || ! is_array($context) || ! array_is_list($context) || ! array_all($context, SharedItem::isValid(...))) {
            self::refuse(['body' => 'The message is malformed.']);
        }
        $text = trim($text);
        $catalog = Catalog::current();
        $errors = array_filter([
            'text' => match (true) {
                $text === '' => $catalog->message('assistant.errors.empty'),
                mb_strlen($text) > self::TEXT => $catalog->message('assistant.errors.too_long', ['max' => self::TEXT]),
                default => null,
            },
            'context' => match (true) {
                count($context) > self::SHARED => $catalog->message('assistant.errors.too_much_shared', ['max' => self::SHARED]),
                array_any($context, fn (mixed $sent): bool => SharedItem::isTooLarge($sent)) => $catalog->message('assistant.errors.too_large'),
                default => null,
            },
        ]);
        if ($errors !== []) {
            self::refuse($errors);
        }

        /** @var list<array<string, mixed>> $context */
        return [$text, array_map(fn (array $sent): SharedItem => new SharedItem($sent), $context)];
    }

    public static function title(Request $request): string
    {
        $title = self::object($request, ['title'])['title'] ?? '';
        if (! is_string($title)) {
            self::refuse(['body' => 'The title is malformed.']);
        }
        $title = trim($title);

        return $title !== '' && mb_strlen($title) <= self::TITLE ? $title : self::refuse(['title' => Catalog::current()->message('assistant.errors.title', ['max' => self::TITLE])]);
    }

    /** @return non-empty-list<ApprovalAnswer> */
    public static function answers(Request $request): array
    {
        $sent = self::object($request, ['answers'])['answers'] ?? null;
        if (! is_array($sent) || ! array_is_list($sent)) {
            self::refuse(['body' => 'The answers are malformed.']);
        }
        $answers = [];
        foreach ($sent as $answer) {
            $reason = is_array($answer) ? $answer['reason'] ?? null : null;
            if (! is_array($answer) || ! is_string($answer['id'] ?? null) || ! is_bool($answer['approved'] ?? null) || array_diff(array_keys($answer), ['id', 'approved', 'reason']) !== []
                || $reason !== null && (! is_string($reason) || mb_strlen($reason) > self::REASON)) {
                self::refuse(['body' => 'The answers are malformed.']);
            }
            $answers[] = new ApprovalAnswer($answer['approved'], $answer['id'], $reason ?? Absent::Property);
        }

        return $answers === [] ? self::unanswered() : $answers;
    }

    public static function unanswered(): never
    {
        self::refuse(['answers' => Catalog::current()->message('assistant.errors.answers')]);
    }

    /**
     * @param  list<string>  $takes
     * @return array<string, mixed>
     */
    private static function object(Request $request, array $takes): array
    {
        /** @var array<string, mixed> $body */
        $body = $request->isJson() ? $request->json()->all() : [];
        if (! $request->isJson() || array_diff(array_keys($body), $takes) !== []) {
            self::refuse(['body' => 'The body is JSON with '.implode(' and ', $takes).' alone.']);
        }

        return $body;
    }

    /**
     * In JSON whatever the request accepts, since one for a stream would be sent back to its page.
     *
     * @param  non-empty-array<string, string>  $errors
     */
    private static function refuse(array $errors): never
    {
        throw new HttpResponseException(response()->json(['message' => array_first($errors), 'errors' => array_map(fn (string $error): array => [$error], $errors)], 422));
    }
}
