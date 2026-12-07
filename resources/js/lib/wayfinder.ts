export type HttpMethod = 'get' | 'post' | 'put' | 'patch' | 'delete';

export interface RouteDefinition<M extends HttpMethod = HttpMethod> {
    url: string;
    method: M;
}

export interface FormDefinition {
    action: string;
    method: HttpMethod;
}

export function defineRoute<M extends HttpMethod>(url: string, method: M) {
    const fn = (): RouteDefinition<M> => ({ url, method });
    fn.url = (): string => url;
    fn.form = (): FormDefinition => ({ action: url, method });
    return fn;
}

export function defineParamRoute<M extends HttpMethod, P = number | string>(
    buildUrl: (param: P) => string,
    method: M,
) {
    const fn = (param: P): RouteDefinition<M> => ({
        url: buildUrl(param),
        method,
    });
    fn.url = (param: P): string => buildUrl(param);
    fn.form = (param: P): FormDefinition => ({
        action: buildUrl(param),
        method,
    });
    return fn;
}
