import { defineCollection } from 'astro:content';
import { docsLoader } from '@astrojs/starlight/loaders';
import { docsSchema } from '@astrojs/starlight/schema';
import { z } from 'astro/zod';

export const collections = {
	docs: defineCollection({
		loader: docsLoader(),
		// `/llms.txt` chooses between pages by this line alone.
		schema: docsSchema({ extend: z.object({ description: z.string().min(1) }) }),
	}),
};
