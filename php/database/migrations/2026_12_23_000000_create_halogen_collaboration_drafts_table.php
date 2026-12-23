<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('halogen_collaboration_drafts', function (Blueprint $table): void {
            $table->ulid('id')->primary();
            // MySQL and MariaDB index a key of 3,072 bytes at most.
            $table->string('panel', 64);
            $table->string('resource', 128);
            $table->string('record_key');
            $table->string('field');
            // In base64: a binary column of MySQL holds 64 KB, which a long article outgrows.
            $table->longText('state');
            $table->unsignedBigInteger('version');
            $table->timestamps();
            $table->unique(['panel', 'resource', 'record_key', 'field'], 'halogen_collaboration_drafts_document_unique');
            $table->index(['panel', 'updated_at']);
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('halogen_collaboration_drafts');
    }
};
