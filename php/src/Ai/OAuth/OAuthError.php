<?php

declare(strict_types=1);

namespace Halogen\Ai\OAuth;

use Exception;
use Illuminate\Http\JsonResponse;

/**
 * What an endpoint of the server answers a wrong request (RFC 6749, section 5.2).
 *
 * @internal
 */
final class OAuthError extends Exception
{
    private function __construct(public readonly string $error, string $description)
    {
        parent::__construct($description);
    }

    public static function make(string $error, string $description): self
    {
        return new self($error, $description);
    }

    public static function request(string $description): self
    {
        return new self('invalid_request', $description);
    }

    public static function client(string $description): self
    {
        return new self('invalid_client', $description);
    }

    public static function grant(string $description): self
    {
        return new self('invalid_grant', $description);
    }

    public static function target(string $description): self
    {
        return new self('invalid_target', $description);
    }

    public static function metadata(string $description): self
    {
        return new self('invalid_client_metadata', $description);
    }

    /** The client's mistake is no fault of the application's. */
    public function report(): void {}

    public function render(): JsonResponse
    {
        $status = match ($this->error) {
            'invalid_client' => 401,
            'temporarily_unavailable' => 503,
            default => 400,
        };

        return new JsonResponse(['error' => $this->error, 'error_description' => $this->getMessage()], $status, ['Cache-Control' => 'no-store']);
    }
}
