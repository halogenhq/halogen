<?php

declare(strict_types=1);

namespace Halogen\Api;

use Closure;
use Halogen\Ai\ProgramEntry;
use Halogen\PanelResources;
use Halogen\Records\Exposed;
use Halogen\Records\ProgramRecords;
use Halogen\Records\StaleVersion;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Http\Response;
use Illuminate\Validation\ValidationException;
use Symfony\Component\HttpFoundation\Response as BaseResponse;
use Symfony\Component\HttpKernel\Exception\BadRequestHttpException;

/**
 * What the calls of a resource share: the resource as the token has it, the body, and the answer with its version. It is
 * of one request, and a route keeps its controller, so a method asks for it and never a constructor.
 *
 * @internal
 */
final readonly class ApiCall
{
    public Exposed $at;

    public function __construct(private Request $request, private ProgramRecords $records, PanelResources $resources, #[RouteParameter('resource')] string $resource)
    {
        /** @var \Halogen\Resource<Model> $found */
        $found = $resources->get($resource);
        $this->at = new Exposed($found, $found->resolveApi(), ProgramEntry::of($request));
    }

    /** @return array<string, mixed> The object that the body holds, or nothing for an empty one. */
    public static function body(Request $request): array
    {
        $content = trim($request->getContent());
        if ($content === '') {
            return [];
        }
        if (! json_validate($content) || ! str_starts_with($content, '{')) {
            throw new BadRequestHttpException('The body is a JSON object.');
        }

        /** @var array<string, mixed> */
        return $request->json()->all();
    }

    /**
     * An object in the body, whose own errors point under it.
     *
     * @param  array<string, mixed>  $body
     * @return array<string, mixed>
     *
     * @throws ValidationException
     */
    public static function object(array $body, string $name): array
    {
        $value = $body[$name] ?? [];
        if (! is_array($value) || $value !== [] && array_is_list($value)) {
            throw ValidationException::withMessages([$name => 'It is an object.']);
        }

        /** @var array<string, mixed> */
        return $value;
    }

    /**
     * @param  array<string, mixed>  $body
     * @param  list<string>  $parts
     *
     * @throws ValidationException
     */
    public static function refuseOthers(array $body, array $parts): void
    {
        ProgramRecords::refuseUnknown($body, $parts, '');
    }

    /**
     * Answers with a record that was read or written. One that the program may not read back leaves the body out.
     *
     * @param  array<string, mixed>|null  $attributes
     */
    public function record(Model $record, ?array $attributes, int $status = 200): BaseResponse
    {
        if ($attributes === null) {
            return new Response('', $status === 200 ? 204 : $status, ['Cache-Control' => 'no-store']);
        }
        $response = new JsonResponse((object) $attributes, $status, ['Cache-Control' => 'private, no-cache']);
        $version = $this->records->version($this->at, $record);

        return $version === null ? $response : $response->header('ETag', EntityTag::of(ProgramRecords::key($record), $version));
    }

    public function url(Model $record): string
    {
        return url($this->request->path().'/'.rawurlencode(ProgramRecords::key($record)));
    }

    /** @param Closure(): BaseResponse $write */
    public function write(Closure $write): BaseResponse
    {
        try {
            return $write();
        } catch (StaleVersion $stale) {
            return Problems::stale(EntityTag::of(ProgramRecords::key($stale->record), $this->records->version($stale->at, $stale->record) ?? ''), $this->records->readBack($stale->at, $stale->record));
        }
    }
}
