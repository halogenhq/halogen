<?php

declare(strict_types=1);

namespace Halogen\Records;

use Closure;
use Illuminate\Validation\ValidationException;

/**
 * Moves the errors of a part of what a program sent under the part's name.
 *
 * @internal
 */
final class Invalid
{
    /**
     * @template TResult
     *
     * @param  Closure(): TResult  $run
     * @param  array<string, string>  $renamed  Where an error of the part goes instead, by its name.
     * @return TResult
     *
     * @throws ValidationException
     */
    public static function under(string $part, Closure $run, array $renamed = []): mixed
    {
        try {
            return $run();
        } catch (ValidationException $invalid) {
            $moved = [];
            foreach ($invalid->errors() as $path => $messages) {
                $first = explode('.', (string) $path)[0];
                $moved[match (true) {
                    isset($renamed[$first]) => $renamed[$first],
                    $path === '' => $part,
                    default => "{$part}.{$path}",
                }] = $messages;
            }
            throw ValidationException::withMessages($moved);
        }
    }
}
