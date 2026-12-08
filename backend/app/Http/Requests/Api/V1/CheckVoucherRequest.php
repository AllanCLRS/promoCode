<?php

namespace App\Http\Requests\Api\V1;

use Illuminate\Foundation\Http\FormRequest;

final class CheckVoucherRequest extends FormRequest
{
    /**
     * @return array<string, mixed>
     */
    public function rules(): array
    {
        // Input is already trimmed, and blank strings turned into null, by the global middleware.
        return [
            'code' => ['required', 'string', 'max:64'],
        ];
    }

    /**
     * @return array<string, string>
     */
    public function messages(): array
    {
        return [
            'code.required' => 'Saisissez un code promo.',
            'code.string' => 'Le code promo doit être un texte.',
            'code.max' => 'Ce code promo est trop long.',
        ];
    }

    public function code(): string
    {
        return $this->string('code')->toString();
    }
}
