<?php

declare(strict_types=1);

namespace Halogen\Api;

use Halogen\Records\InsufficientScope;
use Halogen\Schema\Absent;
use Halogen\Schema\Problem;
use Halogen\Schema\ProblemError;
use Halogen\Schema\ResourceRecord;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Validation\ValidationException;
use Symfony\Component\HttpFoundation\Response;
use Throwable;

/**
 * The API's errors as RFC 9457's problem details.
 *
 * @internal
 */
final class Problems
{
    private const array KEPT_HEADERS = ['Allow', 'Retry-After', 'WWW-Authenticate', 'X-RateLimit-Limit', 'X-RateLimit-Remaining', 'X-RateLimit-Reset'];

    /** What Laravel's handler made of an exception, whose status and headers it keeps. */
    public static function of(Request $request, Response $response, Throwable $exception): JsonResponse
    {
        $status = $response->getStatusCode();
        if ($exception instanceof ValidationException) {
            return self::invalid($request, $exception);
        }
        $title = self::title($status);
        $isTold = $status >= 500 ? config()->boolean('app.debug') || $status === Response::HTTP_SERVICE_UNAVAILABLE : $status !== Response::HTTP_NOT_FOUND;
        $detail = $isTold ? $exception->getMessage() : '';
        $problem = self::answer(new Problem($title, $status, $detail === '' || $detail === $title ? Absent::Property : $detail));
        foreach (self::KEPT_HEADERS as $header) {
            if ($response->headers->has($header)) {
                $problem->headers->set($header, $response->headers->get($header));
            }
        }
        if ($exception instanceof InsufficientScope) {
            $problem->headers->set('WWW-Authenticate', Challenge::ofScope($request, $exception->scope));
        }

        return $problem;
    }

    /** @param array<string, mixed>|null $record As it is now, for a token that reads it. */
    public static function stale(string $tag, ?array $record): JsonResponse
    {
        return self::answer(new Problem(
            self::title(Response::HTTP_PRECONDITION_FAILED),
            Response::HTTP_PRECONDITION_FAILED,
            'The record changed since the version that `If-Match` names, so nothing was written: read it as it is now, then send its `ETag` again.',
            record: $record === null ? Absent::Property : new ResourceRecord($record),
        ))->header('ETag', $tag);
    }

    private static function invalid(Request $request, ValidationException $exception): JsonResponse
    {
        $errors = [];
        foreach ($exception->errors() as $path => $messages) {
            $message = is_array($messages) ? $messages[0] ?? '' : $messages;
            if (! is_string($message)) {
                continue;
            }
            // No JSON Pointer locates a part of the query string.
            $errors[] = $request->isMethodSafe()
                ? new ProblemError('`'.preg_replace('/^filters\.(.+)$/', 'filter[$1]', (string) $path)."`: {$message}")
                : new ProblemError($message, self::pointer((string) $path));
        }

        return self::answer(new Problem(self::title($exception->status), $exception->status, $exception->getMessage(), $errors));
    }

    private static function pointer(string $path): string|Absent
    {
        return $path === '' ? Absent::Property : implode('', array_map(fn (string $part): string => '/'.str_replace(['~', '/'], ['~0', '~1'], $part), explode('.', $path)));
    }

    /** Symfony has RFC 9110's phrase for a 422, and the API answers with RFC 4918's in every language. */
    private static function title(int $status): string
    {
        return $status === 422 ? 'Unprocessable Entity' : Response::$statusTexts[$status] ?? 'Error';
    }

    private static function answer(Problem $problem): JsonResponse
    {
        return new JsonResponse($problem, $problem->status, ['Content-Type' => 'application/problem+json', 'Cache-Control' => 'no-store']);
    }
}
