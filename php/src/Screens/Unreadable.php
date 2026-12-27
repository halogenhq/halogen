<?php

declare(strict_types=1);

namespace Halogen\Screens;

use Exception;
use Halogen\Ai\Tools\ToolError;
use Halogen\Records\InsufficientScope;
use Halogen\Support\Offered;
use Illuminate\Validation\ValidationException;
use Throwable;

/**
 * A part that its viewer can't read.
 *
 * @internal
 */
final class Unreadable extends Exception
{
    /** @param non-empty-list<Fault> $faults */
    public function __construct(public readonly array $faults)
    {
        parent::__construct(implode(' ', array_map(fn (Fault $fault): string => "{$fault->path}: {$fault->message}", $faults)));
    }

    public static function at(string $path, string $message): self
    {
        return new self([new Fault($path, $message)]);
    }

    /** @param list<string> $columns Those of the list that the viewer may read. */
    public static function column(string $name, array $columns): string
    {
        return "These records have no column `{$name}` that you may read.".Offered::names('columns', $columns);
    }

    /**
     * @param  Throwable  $refused  What a gate or the list's own words refused. A failure of the application's goes on.
     *
     * @throws Throwable
     */
    public static function of(Throwable $refused, string $path): self
    {
        if ($refused instanceof ValidationException) {
            $faults = [];
            foreach ($refused->errors() as $name => $messages) {
                foreach (is_array($messages) ? $messages : [] as $message) {
                    $faults[] = new Fault("{$path}.{$name}", is_string($message) ? $message : '');
                }
            }

            return $faults === [] ? throw $refused : new self($faults);
        }

        return self::at($path, $refused instanceof InsufficientScope ? 'These records need an access that this conversation doesn\'t hold.' : (ToolError::of($refused) ?? throw $refused)->getMessage());
    }
}
