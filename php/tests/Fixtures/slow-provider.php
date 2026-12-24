<?php

declare(strict_types=1);

// A provider that stops in the middle of an event until a line on its input, and hangs up if none comes.
$server = stream_socket_server('tcp://127.0.0.1:0');
assert(is_resource($server));
echo stream_socket_get_name($server, false).PHP_EOL;
$client = stream_socket_accept($server, 10);
assert(is_resource($client));
fread($client, 65536);
$send = fn (string $text): int|false => fwrite($client, dechex(strlen($text))."\r\n{$text}\r\n");
fwrite($client, "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n");
$send('data: {"choices":[{"delta":{"content":"Four "}}]}'."\n\n".'data: {"choices":[{"del');
$input = [STDIN];
$none = null;
if (stream_select($input, $none, $none, 60) !== 1) {
    exit(1);
}
$send('ta":{"content":"posts."}}]}'."\n\n".'data: {"choices":[{"delta":{},"finish_reason":"stop"}]}'."\n\ndata: [DONE]\n\n");
fwrite($client, "0\r\n\r\n");
fclose($client);
