Dx WWW, will be the best web framework in the world!
It will have reactivity like svelt, simple like nuxtjs and production ready like nextjs!!!
But, our target is not to copy them - we will take what they did right and remove what wrong to make the perfect web framework for the next generation of web apps!!!
<!-- app/page.dx -->
```dx
  // 1. Reactive State (Compiled to SharedArrayBuffer slots)
  // No hooks, no dependency arrays. Just variables.
  let count = 0;
  
  // 2. Binary RPC (Uses dx-query + dx-serializer automatically)
  // This function never exists in the client bundle. It's a binary endpoint.
  async function saveData() {
    "use server"; 
    return db.users.create({ visits: count });
  }

<page>
  <div class="flex bg-red-500">
    <!-- 3. DX Icon (Zero import, auto-fetched binary SVG) -->
    <icon name="ph:rocket-launch-duotone" class="bg-red-500" />
    
    <h1 class="text-gradient">Binary Dawn</h1>
    
    <!-- 4. DX UI Component (Versioned via DX Forge) -->
    <ui:card>
      <p>Count is: {count}</p>
      
      <!-- 5. DX Media (Instant optimized usage) -->
      <img src="dx:media/unsplash/random?tech" class="rounded-lg" />
      
      <ui:button @click="count++">Increment</ui:button>
      <ui:button variant="outline" @click="saveData()">Save</ui:button>
    </ui:card>
  </div>
</page>
```

```css
  /* We will generate css from classnames like tailwindcss but we will put them in transparent files but not in some build files so that we can edit the generated css and it will be a two way communication - like let's say you have a custom class with css file and if you put @ sign in that custom class then thanks to dx extension we will transform it to atomic classnames so it will be a two way communication and alongside more game changing dx-style features!!! */
  .flex {
    dislay: flex;
  }
  .bg-red-500 {
    background-color: red;
  }
```