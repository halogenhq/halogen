<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Closure;
use Halogen\Schema\MessageChunk;
use Halogen\Schema\StartChunk;
use Illuminate\Support\Sleep;
use Illuminate\Support\Traits\Localizable;
use Symfony\Component\HttpFoundation\StreamedResponse;

/**
 * The AI SDK's UI message stream: each chunk a server-sent event, then `[DONE]`.
 *
 * @internal
 */
final class MessageStream
{
    use Localizable;

    /** @param Closure(Closure(list<MessageChunk>): void): void $write */
    public static function of(Closure $write): StreamedResponse
    {
        // The panel's middleware puts the application's locale back before the response is sent.
        $locale = app()->getLocale();

        return new StreamedResponse(function () use ($write, $locale): void {
            // The run goes on without its reader, who finds it when they come back.
            ignore_user_abort(true);
            set_time_limit(0);
            (new self)->withLocale($locale, fn () => $write(self::send(...)));
            self::write("data: [DONE]\n\n");
        }, headers: [
            'Content-Type' => 'text/event-stream',
            'Cache-Control' => 'private, no-store, no-transform',
            'X-Accel-Buffering' => 'no',
            'x-vercel-ai-ui-message-stream' => 'v1',
        ]);
    }

    /** An answer that another request runs: its row as it is, then as it changes. */
    public static function follow(ConversationMessage $answer): StreamedResponse
    {
        return self::of(function (Closure $send) use ($answer): void {
            $transcript = new Transcript;
            $send([new StartChunk($answer->id, Conversations::metadata($answer, AnswerStatus::Running))]);
            while (true) {
                $send($transcript->advance($answer->shownParts()));
                $status = Conversations::statusOf($answer);
                if ($status !== AnswerStatus::Running) {
                    $send($transcript->end($status, Conversations::metadata($answer, $status), Steps::read($answer->steps)->error));

                    return;
                }
                Sleep::for(1)->second();
                $answer = $answer->fresh();
                if ($answer === null || connection_aborted() === 1) {
                    return;
                }
            }
        });
    }

    /** @param list<MessageChunk> $chunks None of a run that only says it goes on, which a proxy hears. */
    private static function send(array $chunks): void
    {
        self::write($chunks === [] ? ":\n\n" : implode('', array_map(
            fn (MessageChunk $chunk): string => 'data: '.json_encode($chunk, JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_PRESERVE_ZERO_FRACTION | JSON_INVALID_UTF8_SUBSTITUTE)."\n\n",
            $chunks,
        )));
    }

    private static function write(string $text): void
    {
        echo $text;
        if (ob_get_level() > 0) {
            ob_flush();
        }
        flush();
    }
}
