<?php

declare(strict_types=1);

namespace Halogen\Files;

use Halogen\Schema\FileViewer;

/**
 * What a file is by its first bytes. Its name, its extension and the type that a disk reports are the uploader's to choose.
 * HTML, SVG and XML are never here, since they would run in the panel's origin.
 *
 * @internal
 */
final readonly class FileType
{
    /** The longest signature lies within them: the document type of a WebM file's header. */
    public const int HEAD = 64;

    private function __construct(public string $mimeType, public FileViewer $viewer) {}

    /** Null for a file that the panel only downloads. */
    public static function of(string $head): ?self
    {
        $head = substr($head, 0, self::HEAD);

        return match (true) {
            str_starts_with($head, "\x89PNG\r\n\x1a\n") => new self('image/png', FileViewer::Image),
            str_starts_with($head, "\xff\xd8\xff") => new self('image/jpeg', FileViewer::Image),
            str_starts_with($head, 'GIF87a'), str_starts_with($head, 'GIF89a') => new self('image/gif', FileViewer::Image),
            str_starts_with($head, '%PDF-') => new self('application/pdf', FileViewer::Pdf),
            str_starts_with($head, 'RIFF') => match (substr($head, 8, 4)) {
                'WEBP' => new self('image/webp', FileViewer::Image),
                'WAVE' => new self('audio/wav', FileViewer::Audio),
                default => null,
            },
            str_starts_with($head, "\x1a\x45\xdf\xa3") => str_contains($head, "\x42\x82\x84webm") ? new self('video/webm', FileViewer::Video) : null,
            str_starts_with($head, 'OggS') => str_contains($head, 'OpusHead') || str_contains($head, "\x01vorbis") ? new self('audio/ogg', FileViewer::Audio) : null,
            str_starts_with($head, 'fLaC') => new self('audio/flac', FileViewer::Audio),
            str_starts_with($head, 'ID3'), self::isMpegFrame($head) => new self('audio/mpeg', FileViewer::Audio),
            substr($head, 4, 4) === 'ftyp' => match (substr($head, 8, 4)) {
                'avif', 'avis' => new self('image/avif', FileViewer::Image),
                'M4A ', 'M4B ' => new self('audio/mp4', FileViewer::Audio),
                'qt  ' => new self('video/quicktime', FileViewer::Video),
                'isom', 'iso2', 'iso3', 'iso4', 'iso5', 'iso6', 'mp41', 'mp42', 'avc1', 'dash', 'M4V ', 'MSNV' => new self('video/mp4', FileViewer::Video),
                default => null,
            },
            default => null,
        };
    }

    // A frame of layer III with a version, a bitrate and a sample rate that exist.
    private static function isMpegFrame(string $head): bool
    {
        if (strlen($head) < 3 || $head[0] !== "\xff") {
            return false;
        }
        [$version, $rates] = [ord($head[1]), ord($head[2])];

        return ($version & 0xE6) === 0xE2 && ($version & 0x18) !== 0x08 && ! in_array($rates >> 4, [0, 15], true) && ($rates & 0x0C) !== 0x0C;
    }
}
