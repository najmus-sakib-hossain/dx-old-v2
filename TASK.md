Currently we are using dx serializer rules for for check link rules - but I want the rules to be more open so that peoeple who don't know even know how to code just update the dx serializer rules list to update dx check lint rules and that goes same for formatter rules - we have another languages support but for now just look in dx check and test first against biome as we must beat biome to lint and format js,ts,jsx,tsx files faster at least 5x faster than biome and with our dx-serializer rules as a list - so please study the crates check folder test can it beat biome 5x? Give me brutal truths!!!

This is a big task so please make sure to create a tasklist and complete all todos one by one systemitically - And don't ask useless questions and try to it in one go as otherwise it will take too much tokens - so please try to do it as efficiently as possible!!!
1. Currently at all admin pages there is 3 tabs - but remove those 3 tabs layout and show the page tabs as the default page sections!!!
2. Please check all of the submenu pages and make sure to put at least 5 items in each of the submenu pages so that we can see them correctly!!!
Please create more seeded data and show current seeded from the database!!!
```ts
            {
                title: 'Hero Slider Section',
                href: '/admin/sections/hero-slider',
                icon: Layers,
            },
            {
                title: 'Feature Cards Section',
                href: '/admin/sections/feature-cards',
                icon: Layout,
            },
            {
                title: 'Testimonials Section',
                href: '/admin/sections/testimonials',
                icon: Star,
            },
            {
                title: 'Gallery Section',
                href: '/admin/sections/gallery',
                icon: Image,
            },
            {
                title: 'CTA Banner Section',
                href: '/admin/sections/cta-banner',
                icon: Layout,
            },
            {
                title: 'Other Concerns Section',
                href: '/admin/sections/other-concerns',
                icon: Building2,
            },
```

3. Please fix these admin pages pages:
- http://127.0.0.1:8000/admin/pages/about
```console
about:25 ReferenceError: Input is not defined
    at Object.render (about.tsx:562:66)


The above error occurred in the <Controller> component.

React will try to recreate this component tree from scratch using the error boundary you provided, ErrorBoundary.

about:25 Error caught by boundary: ReferenceError: Input is not defined
    at Object.render (about.tsx:562:66)
 
{componentStack: '\n    at Controller (http://[::1]:5173/node_modules…:5173/resources/js/components/providers.tsx:8:13)'}
```
- http://127.0.0.1:8000/admin/pages/media
```console
[plugin:vite:react-babel] D:\Development File\nex-realstate-latest\resources\js\pages\admin\pages\media.tsx: Unexpected token, expected "," (150:4)
  153 |         null,
D:/Development File/nex-realstate-latest/resources/js/pages/admin/pages/media.tsx:150:4
148 |          },
149 |      }
150 |      const updateNews = useUpdateNewsArticle();
    |      ^
151 |      const deleteNews = useDeleteNewsArticle();
152 |      const [editingArticle, setEditingArticle] = useState<NewsArticle | null>(
    at constructor (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:367:19)
    at TypeScriptParserMixin.raise (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:6624:19)
    at TypeScriptParserMixin.unexpected (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:6644:16)
    at TypeScriptParserMixin.expect (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:6924:12)
    at TypeScriptParserMixin.parseParenAndDistinguishExpression (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:11733:14)
    at TypeScriptParserMixin.parseExprAtom (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:11395:23)
    at TypeScriptParserMixin.parseExprAtom (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:4793:20)
    at TypeScriptParserMixin.parseExprSubscripts (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:11145:23)
    at TypeScriptParserMixin.parseUpdate (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:11130:21)
    at TypeScriptParserMixin.parseMaybeUnary (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:11110:23)
    at TypeScriptParserMixin.parseMaybeUnary (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:9890:18)
    at TypeScriptParserMixin.parseMaybeUnaryOrPrivate (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:10963:61)
    at TypeScriptParserMixin.parseExprOpBaseRightExpr (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:11050:34)
    at TypeScriptParserMixin.parseExprOpRightExpr (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:11045:21)
    at TypeScriptParserMixin.parseExprOp (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:11011:27)
    at TypeScriptParserMixin.parseExprOp (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:9365:18)
    at TypeScriptParserMixin.parseExprOp (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:11017:21)
    at TypeScriptParserMixin.parseExprOp (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:9365:18)
    at TypeScriptParserMixin.parseExprOps (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:10972:17)
    at TypeScriptParserMixin.parseMaybeConditional (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:10945:23)
    at TypeScriptParserMixin.parseMaybeAssign (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:10895:21)
    at TypeScriptParserMixin.parseMaybeAssign (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:9839:20)
    at D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:10864:39
    at TypeScriptParserMixin.allowInAnd (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:12495:16)
    at TypeScriptParserMixin.parseMaybeAssignAllowIn (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:10864:17)
    at TypeScriptParserMixin.parseVar (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:13460:91)
    at TypeScriptParserMixin.parseVarStatement (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:13306:10)
    at TypeScriptParserMixin.parseVarStatement (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:9469:31)
    at TypeScriptParserMixin.parseStatementContent (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:12927:23)
    at TypeScriptParserMixin.parseStatementContent (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:9569:18)
    at TypeScriptParserMixin.parseStatementLike (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:12843:17)
    at TypeScriptParserMixin.parseStatementListItem (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:12823:17)
    at TypeScriptParserMixin.parseBlockOrModuleBlockBody (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:13392:61)
    at TypeScriptParserMixin.parseBlockBody (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:13385:10)
    at TypeScriptParserMixin.parseBlock (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:13373:10)
    at TypeScriptParserMixin.parseFunctionBody (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:12174:24)
    at TypeScriptParserMixin.parseFunctionBodyAndFinish (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:12160:10)
    at TypeScriptParserMixin.parseFunctionBodyAndFinish (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:9223:18)
    at D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:13521:12
    at TypeScriptParserMixin.withSmartMixTopicForbiddingContext (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:12477:14)
    at TypeScriptParserMixin.parseFunction (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:13520:10)
    at TypeScriptParserMixin.parseExportDefaultExpression (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:13983:19)
    at TypeScriptParserMixin.parseExportDefaultExpression (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:9463:18)
    at TypeScriptParserMixin.parseExport (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:13904:25)
    at TypeScriptParserMixin.parseExport (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:9446:20)
    at TypeScriptParserMixin.parseStatementContent (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:12954:27)
    at TypeScriptParserMixin.parseStatementContent (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:9569:18)
    at TypeScriptParserMixin.parseStatementLike (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:12843:17)
    at TypeScriptParserMixin.parseModuleItem (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:12820:17)
    at TypeScriptParserMixin.parseBlockOrModuleBlockBody (D:\Development File\nex-realstate-latest\node_modules\@babel\parser\lib\index.js:13392:36)```

Even through as you are saying there is color picker but when I click on color picker it don't shows color changer + Services has many items but make sure that evey site header should be present, services has different services so that its why its not showing correctly - As the site header there are some categories of services and when clikc on categories like productions it will show all services with that categories - so please fix current services with site header issus!!!

At frontend about us page there is "Leadership Team" section and "Board of Advisors" sections with images but I want when they are being hovered it will show hovercard with those people's socila media like facebook, linkedin links will show on shadcn-ui hovercard - so first at the social media in about us members and then show them in the frotned and also update the about us admin panel with then social media links of those peoples!!!


1. At homepage there is services list but the services slug page and services main frontend page with site header categories are not correctly connected so please connect them!!!
2. At admin panel theme swithcer page there is no color picker so how someone going to change the colors so please use color pickers and make sure that  when the color change is saved on theme switcher it will change the value of the shadcn-ui css variables with the new value!!!

1. Currently about the services and products page categories problem from header - the "products" page is working but still the serivces header submenu pages are not working as submenu will redirect to a page where it shows all services about that submenu category and when you click on services it will show you service details!
2. Now in siteheader no matter in frotned any submenu I click on "projects" menu it all goes to /projects page but with "incoming" shadcn-ui tabs as default so please fix that to show the default page based on the route name correctly!!!
3. Currently at theme switcher admin page we only support light mode so please remove mode switcher and use color picker component like other admin pages and when the color change is saved on theme switcher it will change the value of the shadcn-ui css variables with the new value!!!





1. At frontend aboutus page you didn't added social media hover-card with social media seeded about us "team" and members - so please update the about us seeded data to have social media links of the members and on hover show them correctly!!!
2. The footer contact us should also have hover interactions and framer-motion animations so please add them correctly!!!
3. As you can see that from the screenshot that the media details page is looking bad - so please use shadcn-ui components with framer-motion animations correctly and put align "back" button correctly and show more details and next to the back button please add "Media" button to see all media!!!



1. Please update http://127.0.0.1:8000/admin/pages/home page please put save button for every sections as its very big page
2. At admin panel site setting please put a page called "Theme Switcher" And in there please put all shadcn-ui values and give ability to change all values and reset to default buttona and in that page please use shadcn-ui component and if any values get change it will change the respective shadcn-ui css variables!!!
3. In all admin panel page colors and layout tabs are just dummy so please use rigth the actual section and page values and actual layout values and more (32px) values from the layout page as it will used by normal peopel who don't know about coding



1. Please update the fronted about us page to use shadcn-ui component like hover-card in members cards to show thier social media links and clikcing on them will redirect them to their social media correctly and put framer-motion animatios there too
2. At frontend footer sections please use shadcn-ui components and framer-motion animation and hovering on footer items will show text-underline
3. Ohh, and now I get the services page problems - like the products page as they have categories services also have categories now in the siteheader there are different submenus of services other than our fronten seeded services items so please create services as the header catergores and list them in frotnned pages correctly!!!



1. Currently in admin footer page there the design tab is not connected with the frontend footer section so please connect them correctly and in there there are many text input who don't have character limits and default seeded values so please use our correct text input there
2. At admin popup page and other page is saving things but not showing shadcn-ui sonner toast notifications so please make sure to show toast notifications correctly in all admin panel pages when ever something is saved or error occurs
3. And please identify admin pages with many sections as we should put save button in all of those section separately and if there is only few sections then one save button is fine
4. At admin panel page submenu please create a admin panel page to control the "projects" fronten page!!!
5. At admin panel Testimonials Management "admin/testimonials" page I am seeing no images, only image alts is showing so please show them correctly and make sure the testimonials shows in homepage all seeded testimonials correctly as currently its only showing on dummy testimonial!!!


























2. when I am deleting a project from admin panel projects page then its not showing up in trash tab so please make sure that when I delete in project in will showin trash tabs correctly and do this trash logic in services and media and news too!!!
3. In the admin panel there are many pages where you are using browser native checkbox input replace it with checkbox component for all admin pages!!!







































1. At homepage testimonials sections its not showing seeded data correctlys as there is only testimonials but seeded data has many so please fix it!!!
2. At frontend "Services", "Products" and "Projects" pages - currently the "Learn More" button is just redicting to page button but I want to redirect to a link that can be editable by admin panele so please fix it!!! so please make it work correctly to redirect to a url that is set from admin panel for that respective service, product or project - And also update the seeded data to have those links correctly!!!














1. Please make all homepage sections show by default
2. fix these errors
```console
GET http://127.0.0.1:8000/api/sections/hero-slider 404 (Not Found)
dispatchXhrRequest @ chunk-2FEDLG6S.js?v=5621d6ad:1696
xhr @ chunk-2FEDLG6S.js?v=5621d6ad:1573
dispatchRequest @ chunk-2FEDLG6S.js?v=5621d6ad:2107
Promise.then
_request @ chunk-2FEDLG6S.js?v=5621d6ad:2310
request @ chunk-2FEDLG6S.js?v=5621d6ad:2219
Axios.<computed> @ chunk-2FEDLG6S.js?v=5621d6ad:2346
wrap @ chunk-2FEDLG6S.js?v=5621d6ad:8
queryFn @ use-sections.ts:18
fetchFn @ @tanstack_react-query.js?v=5621d6ad:1066
run @ @tanstack_react-query.js?v=5621d6ad:776
start @ @tanstack_react-query.js?v=5621d6ad:818
fetch @ @tanstack_react-query.js?v=5621d6ad:1113
#executeFetch @ @tanstack_react-query.js?v=5621d6ad:1432
onSubscribe @ @tanstack_react-query.js?v=5621d6ad:1305
subscribe @ @tanstack_react-query.js?v=5621d6ad:19
(anonymous) @ @tanstack_react-query.js?v=5621d6ad:3245
subscribeToStore @ react-dom_client.js?v=5621d6ad:6089
react_stack_bottom_frame @ react-dom_client.js?v=5621d6ad:18567
runWithFiberInDEV @ react-dom_client.js?v=5621d6ad:997
commitHookEffectListMount @ react-dom_client.js?v=5621d6ad:9411
commitHookPassiveMountEffects @ react-dom_client.js?v=5621d6ad:9465
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11040
recursivelyTraversePassiveMountEffects @ react-dom_client.js?v=5621d6ad:11010
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11201
recursivelyTraversePassiveMountEffects @ react-dom_client.js?v=5621d6ad:11010
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11201
recursivelyTraversePassiveMountEffects @ react-dom_client.js?v=5621d6ad:11010
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11033
recursivelyTraversePassiveMountEffects @ react-dom_client.js?v=5621d6ad:11010
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11201
recursivelyTraversePassiveMountEffects @ react-dom_client.js?v=5621d6ad:11010
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11033
recursivelyTraversePassiveMountEffects @ react-dom_client.js?v=5621d6ad:11010
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11055
recursivelyTraversePassiveMountEffects @ react-dom_client.js?v=5621d6ad:11010
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11033
recursivelyTraversePassiveMountEffects @ react-dom_client.js?v=5621d6ad:11010
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11201
recursivelyTraversePassiveMountEffects @ react-dom_client.js?v=5621d6ad:11010
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11066
flushPassiveEffects @ react-dom_client.js?v=5621d6ad:13150
flushPendingEffects @ react-dom_client.js?v=5621d6ad:13088
performSyncWorkOnRoot @ react-dom_client.js?v=5621d6ad:13514
flushSyncWorkAcrossRoots_impl @ react-dom_client.js?v=5621d6ad:13414
flushSpawnedWork @ react-dom_client.js?v=5621d6ad:13067
commitRoot @ react-dom_client.js?v=5621d6ad:12804
commitRootWhenReady @ react-dom_client.js?v=5621d6ad:12016
performWorkOnRoot @ react-dom_client.js?v=5621d6ad:11950
performWorkOnRootViaSchedulerTask @ react-dom_client.js?v=5621d6ad:13505
performWorkUntilDeadline @ react-dom_client.js?v=5621d6ad:36
<HomePage>
exports.createElement @ chunk-KMU3Z7QX.js?v=5621d6ad:793
(anonymous) @ @inertiajs_react.js?v=5621d6ad:13220
App @ @inertiajs_react.js?v=5621d6ad:13235
react_stack_bottom_frame @ react-dom_client.js?v=5621d6ad:18509
renderWithHooksAgain @ react-dom_client.js?v=5621d6ad:5729
renderWithHooks @ react-dom_client.js?v=5621d6ad:5665
updateFunctionComponent @ react-dom_client.js?v=5621d6ad:7475
beginWork @ react-dom_client.js?v=5621d6ad:8525
runWithFiberInDEV @ react-dom_client.js?v=5621d6ad:997
performUnitOfWork @ react-dom_client.js?v=5621d6ad:12561
workLoopSync @ react-dom_client.js?v=5621d6ad:12424
renderRootSync @ react-dom_client.js?v=5621d6ad:12408
performWorkOnRoot @ react-dom_client.js?v=5621d6ad:11766
performWorkOnRootViaSchedulerTask @ react-dom_client.js?v=5621d6ad:13505
performWorkUntilDeadline @ react-dom_client.js?v=5621d6ad:36
<Inertia>
exports.jsxDEV @ react_jsx-dev-runtime.js?v=5621d6ad:247
setup @ app.tsx:66
(anonymous) @ @inertiajs_react.js?v=5621d6ad:13263
Promise.then
createInertiaApp @ @inertiajs_react.js?v=5621d6ad:13262
(anonymous) @ app.tsx:53Understand this error
use-sections.ts:18  GET http://127.0.0.1:8000/api/sections/testimonials 404 (Not Found)
dispatchXhrRequest @ chunk-2FEDLG6S.js?v=5621d6ad:1696
xhr @ chunk-2FEDLG6S.js?v=5621d6ad:1573
dispatchRequest @ chunk-2FEDLG6S.js?v=5621d6ad:2107
Promise.then
_request @ chunk-2FEDLG6S.js?v=5621d6ad:2310
request @ chunk-2FEDLG6S.js?v=5621d6ad:2219
Axios.<computed> @ chunk-2FEDLG6S.js?v=5621d6ad:2346
wrap @ chunk-2FEDLG6S.js?v=5621d6ad:8
queryFn @ use-sections.ts:18
fetchFn @ @tanstack_react-query.js?v=5621d6ad:1066
run @ @tanstack_react-query.js?v=5621d6ad:776
start @ @tanstack_react-query.js?v=5621d6ad:818
fetch @ @tanstack_react-query.js?v=5621d6ad:1113
#executeFetch @ @tanstack_react-query.js?v=5621d6ad:1432
onSubscribe @ @tanstack_react-query.js?v=5621d6ad:1305
subscribe @ @tanstack_react-query.js?v=5621d6ad:19
(anonymous) @ @tanstack_react-query.js?v=5621d6ad:3245
subscribeToStore @ react-dom_client.js?v=5621d6ad:6089
react_stack_bottom_frame @ react-dom_client.js?v=5621d6ad:18567
runWithFiberInDEV @ react-dom_client.js?v=5621d6ad:997
commitHookEffectListMount @ react-dom_client.js?v=5621d6ad:9411
commitHookPassiveMountEffects @ react-dom_client.js?v=5621d6ad:9465
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11040
recursivelyTraversePassiveMountEffects @ react-dom_client.js?v=5621d6ad:11010
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11201
recursivelyTraversePassiveMountEffects @ react-dom_client.js?v=5621d6ad:11010
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11201
recursivelyTraversePassiveMountEffects @ react-dom_client.js?v=5621d6ad:11010
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11033
recursivelyTraversePassiveMountEffects @ react-dom_client.js?v=5621d6ad:11010
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11201
recursivelyTraversePassiveMountEffects @ react-dom_client.js?v=5621d6ad:11010
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11033
recursivelyTraversePassiveMountEffects @ react-dom_client.js?v=5621d6ad:11010
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11055
recursivelyTraversePassiveMountEffects @ react-dom_client.js?v=5621d6ad:11010
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11033
recursivelyTraversePassiveMountEffects @ react-dom_client.js?v=5621d6ad:11010
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11201
recursivelyTraversePassiveMountEffects @ react-dom_client.js?v=5621d6ad:11010
commitPassiveMountOnFiber @ react-dom_client.js?v=5621d6ad:11066
flushPassiveEffects @ react-dom_client.js?v=5621d6ad:13150
flushPendingEffects @ react-dom_client.js?v=5621d6ad:13088
performSyncWorkOnRoot @ react-dom_client.js?v=5621d6ad:13514
flushSyncWorkAcrossRoots_impl @ react-dom_client.js?v=5621d6ad:13414
flushSpawnedWork @ react-dom_client.js?v=5621d6ad:13067
commitRoot @ react-dom_client.js?v=5621d6ad:12804
commitRootWhenReady @ react-dom_client.js?v=5621d6ad:12016
performWorkOnRoot @ react-dom_client.js?v=5621d6ad:11950
performWorkOnRootViaSchedulerTask @ react-dom_client.js?v=5621d6ad:13505
performWorkUntilDeadline @ react-dom_client.js?v=5621d6ad:36
<HomePage>
exports.createElement @ chunk-KMU3Z7QX.js?v=5621d6ad:793
(anonymous) @ @inertiajs_react.js?v=5621d6ad:13220
App @ @inertiajs_react.js?v=5621d6ad:13235
react_stack_bottom_frame @ react-dom_client.js?v=5621d6ad:18509
renderWithHooksAgain @ react-dom_client.js?v=5621d6ad:5729
renderWithHooks @ react-dom_client.js?v=5621d6ad:5665
updateFunctionComponent @ react-dom_client.js?v=5621d6ad:7475
beginWork @ react-dom_client.js?v=5621d6ad:8525
runWithFiberInDEV @ react-dom_client.js?v=5621d6ad:997
performUnitOfWork @ react-dom_client.js?v=5621d6ad:12561
workLoopSync @ react-dom_client.js?v=5621d6ad:12424
renderRootSync @ react-dom_client.js?v=5621d6ad:12408
performWorkOnRoot @ react-dom_client.js?v=5621d6ad:11766
performWorkOnRootViaSchedulerTask @ react-dom_client.js?v=5621d6ad:13505
performWorkUntilDeadline @ react-dom_client.js?v=5621d6ad:36
<Inertia>
exports.jsxDEV @ react_jsx-dev-runtime.js?v=5621d6ad:247
setup @ app.tsx:66
(anonymous) @ @inertiajs_react.js?v=5621d6ad:13263
Promise.then
createInertiaApp @ @inertiajs_react.js?v=5621d6ad:13262
(anonymous) @ app.tsx:53Understand this error
```
3. Current the homepage media section is not connected to media page so please connect them correctly - And also remove the "Read more" from the cards and make sure when the cards clicked anywhere it should redirect to that media details page correctly and please seed some more data as currently we only have 3 data add more 10 data with unslash images and seeded data correctly 


1. At live preview its taking too much time to change to ther viewport so please fix that
2. There are many admin panel pages where you didn't used color picker correctly so please use right color picker component in all admin panel pages!!!
3. As you can see in the screenshot that admin layout tab is not using simple words for magins so please correct words
4. In many many admin panel pages you are still not showign right live preview of sections so please show preview of their respecteve admin panel pages correctly!!!
















1. In homepage at news and media section its redirecting to "news/[slug]" page but we have "media/[slug]" page so please fix that to redirect to media/[slug] page from homepage news and media section and fix it from "news and media" at first sections use the wrong "news/[slug]" page but bottom uses the right "media/[slug]" page!!!
2. At admin panel, when I am clicking on color picker its giving these types errors:
```console

```
3. And through all admin pages when I click on save or any button I am getting these errors in console:
```console
use-sections.ts:57  POST http://127.0.0.1:8000/api/sections/about-story/toggle net::ERR_CONNECTION_REFUSED
dispatchXhrRequest @ chunk-2FEDLG6S.js?v=5621d6ad:1696
xhr @ chunk-2FEDLG6S.js?v=5621d6ad:1573
dispatchRequest @ chunk-2FEDLG6S.js?v=5621d6ad:2107
Promise.then
_request @ chunk-2FEDLG6S.js?v=5621d6ad:2310
request @ chunk-2FEDLG6S.js?v=5621d6ad:2219
httpMethod @ chunk-2FEDLG6S.js?v=5621d6ad:2356
wrap @ chunk-2FEDLG6S.js?v=5621d6ad:8
t0 @ use-sections.ts:57
fn @ @tanstack_react-query.js?v=5621d6ad:1970
run @ @tanstack_react-query.js?v=5621d6ad:776
start @ @tanstack_react-query.js?v=5621d6ad:818
execute @ @tanstack_react-query.js?v=5621d6ad:2009
await in execute
mutate @ @tanstack_react-query.js?v=5621d6ad:2332
handleToggle @ about-story.tsx:70
(anonymous) @ chunk-3Y67QPIG.js?v=5621d6ad:72
(anonymous) @ chunk-ZAPRXLO6.js?v=5621d6ad:86
handleEvent @ chunk-P56SN54T.js?v=5621d6ad:14
executeDispatch @ react-dom_client.js?v=5621d6ad:13622
runWithFiberInDEV @ react-dom_client.js?v=5621d6ad:997
processDispatchQueue @ react-dom_client.js?v=5621d6ad:13658
(anonymous) @ react-dom_client.js?v=5621d6ad:14071
batchedUpdates$1 @ react-dom_client.js?v=5621d6ad:2626
dispatchEventForPluginEventSystem @ react-dom_client.js?v=5621d6ad:13763
dispatchEvent @ react-dom_client.js?v=5621d6ad:16784
dispatchDiscreteEvent @ react-dom_client.js?v=5621d6ad:16765Understand this error
use-sections.ts:57  POST http://127.0.0.1:8000/api/sections/about-story/toggle net::ERR_CONNECTION_REFUSED
```









In services, products, projects and homepage 2nd section there is icons and text for those places please create a global icon picker component that will show all icons from lucide-react and when in select when the icon it cliked will the icons items correctly - users can search icons using shadcn-ui popover command select and will show some popular icons from lucide-react in that icon-picker dropdown and clicking the icon-picker will set the icon correctly in admin panel pages!!!
And in admin panel pages in many pages you are not using shadcn-ui components so please use shadcn-ui components correctly!!! like in admin services page at overlay opacity you are using just a input range so please use shadcn-ui components everywhere correctly!!!


At homepage testimonials, land wanted and news sections and also the about-us and media and news page!!! - you haved hardcoded colors so please use shadcn-ui design sytem colors backgornd, foregroud and others there and please check all frotnend pages and component using hardcoded colors and list them as we have to update them to use shadcn-ui design system colors!!!

Still its just a dummy preview - Shadcn-ui shows component preview can't we do it like that to show actual admin section preview in those pages!!!

At media page its showing cards but they don't hover interactions and clicking on them does nothing so so please use shadcn-ui dialogue compoent and give me full details when they are clicked or move to another page at media and page
And at frontend media and news sections must be connected to media page so when we click on any cards from homepage it will redirect to media/[slug] page details about that News
In the land wanted please homepage sections please use a unslash building image as its looking bad as the screenshot 


In all admin panel pages, we have 3 tabs - 1st tab is for page setting and other 2nd and 3rd tabs will get the styles of thier respective frontend sections or page and show its colors and layout values and please use predifiend tailwindcss classnames like p-2, p-4 here with breakpoint supports - Like just show the classnes of the styles and show its values and make the tailwindcss classnames controllable with selectors and switchers and in the preview just show the frontend code as code preview what shadcn-ui does for component previews!!!
And at colors and numbers inputs please use these two shadcn-ui components:
1. color picker: components\kibo-ui\color-picker\index.tsx
2. number input: resources\js\components\ui\number-field.tsx

Currently at http://127.0.0.1:8000/admin/projects page put a restore project button to restore deleted projects - Currently the project edit page is not redirecting that project edit page so please fix it!!!


In all admin panel pages we have we have 3 tabs - one is for page main setting CMS like features for text and images and we also have 2 other tabs
1. Colors: In here please update the frontned page to have tailwindcss classnames and don't change any current design but just make sure that in the classnames of frontend divs we can give tailwindcss classnames so in the color tab we will show a color picker for background color, text color, border and other colors for that page or sections so ever frotned pages colors should be controllable by the admin page color tab of each sections of pages and make sure to put "Reset to default" which remove our added colors and also put also show preview of the section or the page where the colors we are controlling
2. Layout: In this tab please put layout options for the page or section like padding control - top padding, bottom padding, left padding, right padding - margin control - top margin, bottom margin, left margin, right margin - width control - full width, boxed width, custom width (with input box to give width in px or %) - alignment control - left align, center align, right align - and also put "Reset to default" button which will reset all layout changes to default and also show preview of the section or the page where the layout we are controlling
Make sure to show current saved colors and layout options in the tabs when we open the admin panel page or section and also just show current colors and layout options in the preview of the tabs and put the default values as just the current frontend values!!!




You did great work but please fix these:
1. Currently the home submenu pages are not working correctly - As when I click on show in homepage its giving errors and some are just showing "loading..." instead of anything
2. At http://127.0.0.1:8000/admin/pages/investment - I am getting this:
Something went wrong
We're sorry for the inconvenience. Please try refreshing the page.
3. Currently the admin panel sidebar is working but put there the features that when the page relaods it goes or stays to the sidebar possion that its clicked in as if some clicks on items at the bottom but its reloading the page and putting sidebar scroll from top all over again so please store that position in localstorage and use it correctly and also as this is a react laravel inertia project so there should no reload and it will be a SPA like website!!!


Currently in this admin panel sidebar the pages items are very  messy and unprofessional like -
1. home page has so much sections it should have a sub menu for sections as only home page is getting big if we put everything all togehter - so please create a sub menu about home page with all the sections as the items - and put shadcn-ui tabs(Remove to put current opened tab in localstorage so even the page relaods but still the same tabs is opened) And currently create 3 tabs for all those frontend sections - Page, Colors, Layout - Currently just put page tab and keep the other 2 tabs empty for now
2. Under the home page submenu there is should be all other pages as sidebar items - or create submenu if needed but in all those pages make sure to create those 3 shadcnui tabs correctly!

This is a laravel react inertia project - In this codebase many files and folder are not professoinal - So, please study this codebase make this codebase professiona don't see public dir and env files and I don't github actions just check files and folder stucture of the frontend and admin panel and make sure all files are folder are in place that follows professional best practices correctly and give me a prfoessional read about what is where in this proejct, and in that readme please also put how to create a frontend page and connect it with admin panel dashboard and make it controllable via admin panel - at root "DETAILS.md" file



Design save on cache and database correctly!!!
All Url admin page - new page or current page redirection control!
How many items to show control in admin panel for all list pages
Add items per page control in admin panel for all list pages
Frontend text limits and line clamp to preview text overflow
All page Style - Grid/Flex on breakpoint and colors changer
Admin panel Icon picker and icons file upload option
Home page - Section show / hide option
Admin panel professinal structure and design
File and Folder Professional structure










Javascript -> runtime, package manager, project manager, test-runner, builder
Python -> runtime, package manager, project manager, test-runner
Main shadcn-ui like dx package manager for all languages!!!




Please do these 3 tasks:
1. at frontend homepage top hero section there is a hardcoded building image and sky image but there please do please do these and
4) Multi-frame Support (Admin can add more frame)
Admin একাধিক frame/slide যোগ করতে পারবে
Frame count:
1 frame থাকলে slider হবে না, static section হবে
2 বা তার বেশি frame থাকলে automatic slider/carousel হবে
5) Slider Behavior (Frontend Requirements)
Auto slide: On (default)
Auto slide interval: 3–5 seconds (admin editable recommended)
Loop: On
Pause on hover: Desktop এ On
Swipe support: Mobile এ On
Navigation: Dots (recommended) + Optional arrows
Lazy load images: On (performance)
6) Admin Panel Requirements (Frames Management)
Menu: “Homepage Sections → Left Image Right Content Slider”
Features:
Add Frame
Edit Frame
Delete Frame
Reorder (drag & drop)
Frame status: Active/Inactive (per frame)
Overall section: Enable/Disable
Preview (section/slider preview)

2. Currently in homepage there is already a testimonial section but please update it with carosel and slider make it like the first screenshot I gave you
3. Currently we also have a admin about us page but please now update it with the 2nd screenshot I gave you!!!








Currently frontend services, productions and projects page's "Read more" button does nothing so please in admin panel and frontend put button so that when the button is clicked the button show redirect to a url and with that update all seeded data for services, products and projects to have link in the read more button!!!


















Make sure that in this project every admin and frontend pages has this text logic - many of pages are already doing it but some pages might not have this so please make sure that every pages have these text input features!!!

Hard Limit (Admin validation)
CTA Title: max 70 characters
Highlight Text: max 15 characters
Button Title: max 18 characters
Button Link: URL validation

Soft Limit (Frontend clamp)
CTA Title: max 2 lines (ellipsis)
Button: fixed width/auto padding যাতে break না হয়






coodmidev@gmail.com
Github@12.com



check
style
ui
media
font
icon
markdown/mockup
serializer
i18n
driven 
dcp

* forge, cli, extension
generator, workspace, test,