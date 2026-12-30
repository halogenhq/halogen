<?php

declare(strict_types=1);

namespace Halogen\Files;

use Illuminate\Filesystem\LocalFilesystemAdapter;
use Symfony\Component\HttpFoundation\BinaryFileResponse;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final class FileResponse
{
    /** @param array<string, string> $headers */
    public static function of(FileStorage $storage, string $path, array $headers): Response
    {
        $disk = $storage->disk();
        if (! $disk instanceof LocalFilesystemAdapter) {
            return $disk->response($path, 'file', $headers);
        }
        // It answers a request for a part of the file, which a video's player sends.
        $response = new BinaryFileResponse($disk->path($path), autoEtag: false, autoLastModified: false);
        $response->headers->add($headers);

        return $response;
    }
}
