<?php

use Halogen\Eloquent\UserTable;
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('halogen_conversations', function (Blueprint $table): void {
            $table->ulid('id')->primary();
            $table->string('panel');
            $table->foreignIdFor(UserTable::Conversations->userModel(), 'user_id')->constrained()->cascadeOnDelete();
            $table->text('title');
            $table->ulid('running_message_id')->nullable();
            $table->timestamp('last_message_at');
            $table->timestamps();
            $table->index(['user_id', 'panel', 'last_message_at']);
        });

        Schema::create('halogen_conversation_messages', function (Blueprint $table): void {
            $table->ulid('id')->primary();
            $table->foreignUlid('conversation_id')->constrained('halogen_conversations')->cascadeOnDelete();
            $table->unsignedInteger('position');
            $table->string('role', 16);
            $table->string('status', 32);
            $table->longText('parts');
            $table->longText('steps');
            $table->unsignedBigInteger('input_tokens')->default(0);
            $table->unsignedBigInteger('output_tokens')->default(0);
            $table->timestamps();
            $table->unique(['conversation_id', 'position']);
        });

        // A user's day keeps what it spent when they delete the conversation.
        Schema::create('halogen_conversation_tokens', function (Blueprint $table): void {
            $table->id();
            $table->string('panel');
            $table->foreignIdFor(UserTable::ConversationTokens->userModel(), 'user_id')->constrained()->cascadeOnDelete();
            $table->date('day');
            $table->unsignedBigInteger('tokens')->default(0);
            $table->unique(['user_id', 'panel', 'day']);
        });

        Schema::create('halogen_screens', function (Blueprint $table): void {
            $table->ulid('id')->primary();
            $table->string('panel');
            $table->foreignIdFor(UserTable::Screens->userModel(), 'user_id')->constrained()->cascadeOnDelete();
            $table->text('title');
            $table->longText('screen');
            $table->boolean('shared')->default(false);
            $table->boolean('pinned')->default(false);
            $table->timestamps();
            $table->index(['panel', 'user_id']);
            $table->index(['panel', 'shared']);
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('halogen_screens');
        Schema::dropIfExists('halogen_conversation_tokens');
        Schema::dropIfExists('halogen_conversation_messages');
        Schema::dropIfExists('halogen_conversations');
    }
};
