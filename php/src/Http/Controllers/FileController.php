<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Files\FileLinks;
use Halogen\Files\FileName;
use Halogen\Files\FileStorage;
use Halogen\Files\FileType;
use Halogen\Schema\FileViewer;
use Illuminate\Filesystem\LocalFilesystemAdapter;
use Illuminate\Http\Request;
use League\Flysystem\PathTraversalDetected;
use Symfony\Component\HttpFoundation\BinaryFileResponse;
use Symfony\Component\HttpFoundation\Response;

/**
 * A stored file, for whoever holds a URL that the panel signed. A disk's own temporary URLs can't name a download, and a
 * bucket's are of another origin than the one that the panel's policy lets a page read from.
 *
 * @internal
 */
final class FileController
{
    public function __invoke(Request $request, string $as): Response
    {
        // A link that is over, or that the panel didn't write, tells nothing of the file.
        abort_unless($request->hasValidRelativeSignature(), 404);
        // From the query alone, which is what the signature covers: `input()` would take a JSON body's first.
        [$disk, $path, $name] = array_map(fn (string $key): string => $request->query->getString($key), ['disk', 'file', 'name']);
        $storage = (new FileStorage)->onDisk($disk);
        try {
            abort_unless($storage->disk()->fileExists($path), 404);
        } catch (PathTraversalDetected) {
            abort(404);
        }

        // Read again, since the file may have changed since its link was made.
        $type = FileType::of(FileLinks::head($storage, $path));
        abort_if($as === 'pdf' && $type?->viewer !== FileViewer::Pdf, 404);
        $isShown = $type !== null && $as !== 'download';

        return $this->send($storage, $path, [
            'Content-Type' => $type->mimeType ?? $this->otherType($storage, $path),
            'Content-Disposition' => FileName::disposition($isShown ? 'inline' : 'attachment', $name),
            'Content-Security-Policy' => $as === 'pdf'
                // A browser's PDF viewer doesn't load in a sandbox.
                ? "default-src 'none'; base-uri 'none'; form-action 'none'"
                : "default-src 'none'; base-uri 'none'; form-action 'none'; sandbox",
            'X-Content-Type-Options' => 'nosniff',
            'Referrer-Policy' => 'no-referrer',
            'Cache-Control' => 'private, no-store',
        ]);
    }

    /** @param array<string, string> $headers */
    private function send(FileStorage $storage, string $path, array $headers): Response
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

    // An `<img>` shows an SVG by its type alone. Opened by itself it downloads, so that no script in it runs.
    private function otherType(FileStorage $storage, string $path): string
    {
        return $storage->disk()->mimeType($path) === 'image/svg+xml' ? 'image/svg+xml' : 'application/octet-stream';
    }
}
