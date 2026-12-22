<?php

declare(strict_types=1);

namespace Halogen\Http;

use Illuminate\Contracts\Support\Responsable;
use Illuminate\Http\Request;
use Illuminate\Http\Response;

/**
 * A file that every user gets alike, compressed for the browser and kept by it.
 *
 * @internal
 */
final readonly class StaticFile implements Responsable
{
    /**
     * @param  ?string  $brotli  The contents as the build compressed them.
     * @param  bool  $isNamedByContent  Whether the name changes with the contents, as a chunk's does.
     */
    public function __construct(
        private string $type,
        private string $contents,
        private ?string $brotli = null,
        private bool $isNamedByContent = false,
        private bool $isCompressible = true,
    ) {}

    public static function hash(string $contents): string
    {
        return hash('xxh64', $contents);
    }

    public function toResponse($request): Response
    {
        $hash = self::hash($this->contents);
        $isKept = $this->isNamedByContent || $request->query('id') === $hash;
        $response = new Response(headers: [
            'Content-Type' => $this->type,
            'Cache-Control' => $isKept ? 'public, max-age=31536000, immutable' : 'public, no-cache',
        ]);
        // Weak, since the compressed body and the plain one are the same file.
        $response->setEtag($hash, weak: true);
        if ($this->isCompressible) {
            $response->setVary('Accept-Encoding');
        }
        if ($response->isNotModified($request)) {
            return $response;
        }

        return match ($this->encoding($request)) {
            'br' => $response->setContent($this->brotli)->header('Content-Encoding', 'br'),
            'gzip' => $response->setContent(gzencode($this->contents))->header('Content-Encoding', 'gzip'),
            default => $response->setContent($this->contents),
        };
    }

    private function encoding(Request $request): ?string
    {
        if (! $this->isCompressible) {
            return null;
        }
        // Symfony leaves out an encoding that the browser refuses with `q=0`.
        $accepted = $request->getEncodings();

        return match (true) {
            $this->brotli !== null && in_array('br', $accepted, true) => 'br',
            in_array('gzip', $accepted, true) => 'gzip',
            default => null,
        };
    }
}
