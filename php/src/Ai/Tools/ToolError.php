<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Halogen\Records\InsufficientScope;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Database\Eloquent\ModelNotFoundException;
use Illuminate\Validation\ValidationException;
use RuntimeException;
use Symfony\Component\HttpKernel\Exception\HttpExceptionInterface;
use Throwable;

/**
 * An error that a tool answers with, for the model to correct itself by.
 *
 * @internal
 */
final class ToolError extends RuntimeException
{
    private const array ERRORS = [402 => 'subscription_required', 403 => 'forbidden', 406 => 'unsupported', 409 => 'refused', 410 => 'expired_cursor', 422 => 'invalid', 423 => 'password_confirmation_required'];

    /** @param array<string, mixed> $details What else the model needs, beside the message. */
    public function __construct(public readonly string $error, string $message, public readonly array $details = [])
    {
        parent::__construct($message);
    }

    public function saying(string $more): self
    {
        return new self($this->error, $this->message.$more, $this->details);
    }

    public static function invalidArguments(string $problem): self
    {
        return new self('invalid', "The arguments aren't valid: {$problem}");
    }

    /** One answer for a resource that doesn't exist and for one that is closed, so that neither is revealed. */
    public static function unknownResource(string $slug): self
    {
        return new self('not_found', "No resource `{$slug}` is open to you: describe-resources lists those that are.");
    }

    public static function tooManyCalls(int $seconds): self
    {
        $seconds = max(1, $seconds);

        return new self('rate_limited', "Too many calls: try again in {$seconds} seconds.", ['retryAfter' => $seconds]);
    }

    /** @param string $part The argument that an error of the whole input is about. */
    public static function ofInput(ValidationException $invalid, string $part): self
    {
        $fields = [];
        foreach ($invalid->errors() as $path => $messages) {
            $path = (string) $path;
            $fields[match (true) {
                $path === '' => $part,
                str_starts_with($path, "{$part}.") => substr($path, strlen($part) + 1),
                default => $path,
            }] = $messages;
        }

        return new self('invalid', 'The input isn\'t valid: '.implode(', ', array_keys($fields)).'.', ['fields' => $fields]);
    }

    /** Null for a failure of the application's own, which a client hears nothing of. */
    public static function of(Throwable $failure): ?self
    {
        if ($failure instanceof self) {
            return $failure;
        }
        if ($failure instanceof InsufficientScope) {
            return new self('insufficient_scope', "The credential lacks the scope `{$failure->scope}`: ask the user to grant it.");
        }
        if ($failure instanceof ValidationException) {
            return self::ofInput($failure, 'input');
        }
        $status = match (true) {
            $failure instanceof AuthorizationException => $failure->status() ?? 403,
            $failure instanceof ModelNotFoundException => 404,
            $failure instanceof HttpExceptionInterface => $failure->getStatusCode(),
            default => 500,
        };
        if ($status === 404) {
            return new self('not_found', 'No such record, or none that you may read.');
        }
        if ($status === 429) {
            $after = $failure instanceof HttpExceptionInterface ? $failure->getHeaders()['Retry-After'] ?? 1 : 1;

            return self::tooManyCalls(is_numeric($after) ? (int) $after : 1);
        }

        return isset(self::ERRORS[$status]) ? new self(self::ERRORS[$status], $failure->getMessage() ?: 'The application refused this.') : null;
    }

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return ['error' => $this->error, 'message' => $this->message, ...$this->details];
    }
}
