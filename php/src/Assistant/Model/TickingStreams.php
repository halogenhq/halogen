<?php

declare(strict_types=1);

namespace Halogen\Assistant\Model;

use GuzzleHttp\Psr7\HttpFactory;
use GuzzleHttp\Psr7\Utils;
use Psr\Http\Message\StreamFactoryInterface;
use Psr\Http\Message\StreamInterface;

/**
 * Gives up a read of the provider's answer after a second, so that the run shows it lives while the model thinks. The
 * client's own `read_timeout` would end the wait for the answer's headers too.
 *
 * @internal
 */
final class TickingStreams implements StreamFactoryInterface
{
    public function createStream(string $content = ''): StreamInterface
    {
        return Utils::streamFor($content);
    }

    public function createStreamFromFile(string $filename, string $mode = 'r'): StreamInterface
    {
        return (new HttpFactory)->createStreamFromFile($filename, $mode);
    }

    /** @param resource $resource */
    public function createStreamFromResource($resource): StreamInterface
    {
        stream_set_timeout($resource, 1);

        return Utils::streamFor($resource);
    }
}
