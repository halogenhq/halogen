<?php

declare(strict_types=1);

namespace Halogen\Api;

use Halogen\Files\FileName;
use Halogen\Files\FileResponse;
use Halogen\Records\ProgramFiles;
use Halogen\Records\ProgramRecords;
use League\Flysystem\PathTraversalDetected;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final readonly class FileController
{
    public function __construct(private ProgramRecords $records, private ProgramFiles $files) {}

    public function __invoke(ApiCall $call, string $record, string $file): Response
    {
        $held = $this->files->file($call->at, $this->records->find($call->at, $record), $file) ?? abort(404);
        $disk = $held->storage->disk();
        try {
            abort_unless($disk->fileExists($held->path), 404);
        } catch (PathTraversalDetected) {
            abort(404);
        }

        $name = trim($held->name ?? '');

        return FileResponse::of($held->storage, $held->path, [
            'Content-Type' => $disk->mimeType($held->path) ?: 'application/octet-stream',
            'Content-Disposition' => FileName::disposition('attachment', $name === '' ? $held->path : $name),
            'Content-Security-Policy' => "sandbox; default-src 'none'",
            'X-Content-Type-Options' => 'nosniff',
            'Cache-Control' => 'private, no-cache',
        ]);
    }
}
